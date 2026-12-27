use super::{Plan, ROLES, Role, select, signal};
use crate::Report;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File, Metadata, TryLockError},
    io::{self, Read, Write},
    path::Path,
};

pub(super) const MAX_HISTORY: usize = 256;
pub(crate) const MAX_BYTES: usize = 65_536;
pub(super) const MAX_ATTEMPTS: u8 = 3;
pub(crate) const SCHEMA: &str = "1.5";
pub(crate) const REPORT_SCHEMA: &str = "1.0";

fn supports_cancel(schema: &str) -> bool {
    matches!(schema, "1.4" | SCHEMA)
}

fn supports_controls(schema: &str) -> bool {
    schema == "1.3" || supports_cancel(schema)
}

fn supports_retries(schema: &str) -> bool {
    schema == "1.2" || supports_controls(schema)
}

enum Error {
    Usage,
    Io,
    Invalid,
    Busy,
    Revision,
    Paused,
    Canceled,
    Control,
    Transition,
    Attempts,
    Limit,
}

impl Error {
    fn report(self) -> Report {
        let (status, code, message, hint) = match self {
            Self::Usage => (2, "E-USAGE-001", "Invalid arguments", crate::HELP),
            Self::Io => (
                3,
                "E-WORKFLOW-IO",
                "Cannot access workflow storage",
                "Use a trusted local directory. Init requires a new directory.",
            ),
            Self::Invalid => (
                1,
                "E-WORKFLOW-STATE",
                "Invalid workflow snapshot",
                "Check the snapshot format, plan version and transition history.",
            ),
            Self::Busy => (
                1,
                "E-WORKFLOW-BUSY",
                "Another writer holds the workflow lock",
                "Read the latest status before retrying.",
            ),
            Self::Revision => (
                1,
                "E-WORKFLOW-REVISION",
                "Workflow revision changed",
                "Review the latest status and supply its revision.",
            ),
            Self::Paused => (
                1,
                "E-WORKFLOW-PAUSED",
                "Workflow is paused",
                "Resume the workflow before changing any role.",
            ),
            Self::Canceled => (
                1,
                "E-WORKFLOW-CANCELED",
                "Workflow is canceled",
                "Read the history with workflow status. Start new work in a new directory.",
            ),
            Self::Control => (
                1,
                "E-WORKFLOW-CONTROL",
                "Workflow is already in the requested state",
                "Check workflow_state with workflow status.",
            ),
            Self::Transition => (
                1,
                "E-WORKFLOW-TRANSITION",
                "Transition is unavailable",
                "Check the role state and dependencies. Use workflow retry for failed roles.",
            ),
            Self::Attempts => (
                1,
                "E-WORKFLOW-ATTEMPTS",
                "Role attempt limit reached",
                "Preserve the workflow history and review the failures.",
            ),
            Self::Limit => (
                1,
                "E-WORKFLOW-LIMIT",
                "Insufficient workflow history space",
                "Preserve this snapshot and initialize a new workflow.",
            ),
        };
        Report::fail(status, code, None, message, hint)
    }
}

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}

pub(super) fn valid_reference(id: &str) -> bool {
    id.len() <= 64
        && id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

// Both CLI input and replay use one-based plan positions as keys. The maps
// preserve gaps between deliverables while serializing in canonical order.
#[derive(Default)]
struct References<'a> {
    evidence: BTreeMap<usize, &'a str>,
    artifacts: BTreeMap<usize, &'a str>,
}

impl<'a> References<'a> {
    fn insert(
        map: &mut BTreeMap<usize, &'a str>,
        count: usize,
        n: usize,
        id: &'a str,
    ) -> Option<()> {
        if !(1..=count).contains(&n) || !valid_reference(id) || map.insert(n, id).is_some() {
            return None;
        }
        Some(())
    }

    fn parse(args: &[&'a str], role: &Role) -> Option<Self> {
        let mut refs = Self::default();
        for pair in args.chunks(2) {
            let (map, count, entry) = match pair {
                ["--evidence", entry] => (&mut refs.evidence, role.gates.len(), entry),
                ["--artifact", entry] => (&mut refs.artifacts, role.deliverables.len(), entry),
                _ => return None,
            };
            let (index, id) = entry.split_once('=')?;
            let n = index.parse::<usize>().ok()?;
            if index != n.to_string() {
                return None;
            }
            Self::insert(map, count, n, id)?;
        }
        (refs.evidence.len() == role.gates.len()).then_some(refs)
    }

    fn replay(event: &'a Value, role: &Role, schema: &str) -> Option<Self> {
        let mut refs = Self::default();
        if schema != SCHEMA && event.get("artifacts").is_some() {
            return None;
        }
        for (field, position, map, count) in [
            ("evidence", "gate", &mut refs.evidence, role.gates.len()),
            (
                "artifacts",
                "deliverable",
                &mut refs.artifacts,
                role.deliverables.len(),
            ),
        ] {
            if let Some(items) = event.get(field) {
                for item in items.as_array()? {
                    let n = usize::try_from(item[position].as_u64()?).ok()?;
                    Self::insert(map, count, n, item["reference"].as_str()?)?;
                }
            }
        }
        Some(refs)
    }
}

enum Change<'a> {
    Transition(&'a str),
    Retry,
}

enum Update<'a> {
    Pause,
    Resume,
    Cancel,
    Role(&'a Role, Change<'a>, References<'a>),
}

#[derive(PartialEq)]
enum WorkflowState {
    Active,
    Paused,
    Canceled,
}

impl WorkflowState {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Canceled => "canceled",
        }
    }
}

// Join by plan position because artifact references can omit any deliverable.
fn report_items(planned: &Value, references: &Value, position: &str) -> Value {
    planned
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, description)| {
            let index = i + 1;
            let reference = references
                .as_array()
                .into_iter()
                .flatten()
                .find(|item| item[position] == index)
                .map(|item| &item["reference"]);
            json!({"index": index, "description": description, "reference": reference})
        })
        .collect()
}

struct Workflow {
    plan: Plan,
    state: WorkflowState,
    history: Vec<Value>,
    attempts: [u8; ROLES.len()],
    // None only while reading an unmodified 1.0 snapshot.
    evidence_required_from_revision: Option<usize>,
}

impl Workflow {
    fn new(flags: &[&str]) -> Result<Self, Error> {
        let mut plan = select(flags).ok_or(Error::Usage)?;
        for role in &mut plan.roles {
            role["state"] = if role["selected"] == true {
                json!("pending")
            } else {
                json!("skipped")
            };
        }
        Ok(Self {
            plan,
            state: WorkflowState::Active,
            history: Vec::new(),
            attempts: [0; ROLES.len()],
            evidence_required_from_revision: Some(1),
        })
    }

    fn snapshot(&self, schema: &str) -> Value {
        let mut snapshot = json!({
            "schema_version": schema,
            "scope": "workflow.state",
            "manual_only": true,
            "permissions": [],
            "signals": self.plan.signals,
            "roles": self.plan.roles,
            "revision": self.history.len(),
            "history": self.history,
        });
        if let Some(start) = self.evidence_required_from_revision {
            snapshot["evidence_required_from_revision"] = json!(start);
        }
        if supports_controls(schema) {
            snapshot["workflow_state"] = json!(self.state.as_str());
        }
        if supports_retries(schema) {
            snapshot["max_attempts_per_role"] = json!(MAX_ATTEMPTS);
            for (index, count) in self.attempts.iter().enumerate() {
                snapshot["roles"][index]["attempts"] = json!(count);
            }
        }
        snapshot
    }

    fn report(&self, state_schema: &Value) -> Value {
        let mut roles = Vec::new();
        for (role, attempts) in self.plan.roles.iter().zip(self.attempts) {
            // Passing is terminal for a role, even across retries and controls.
            let pass = self
                .history
                .iter()
                .find(|event| event["role"] == role["role"] && event["to"] == "passed")
                .unwrap_or(&Value::Null);
            roles.push(json!({
                "role": role["role"],
                "selected": role["selected"],
                "state": role["state"],
                "attempts": attempts,
                "passed_revision": pass["revision"],
                "gates": report_items(&role["gates"], &pass["evidence"], "gate"),
                "deliverables": report_items(&role["deliverables"], &pass["artifacts"], "deliverable"),
            }));
        }
        json!({
            "schema_version": REPORT_SCHEMA,
            "scope": "workflow.report",
            "state_schema_version": state_schema,
            "manual_only": true,
            "permissions": [],
            "revision": self.history.len(),
            "workflow_state": self.state.as_str(),
            "roles": roles,
        })
    }

    fn apply(&mut self, update: Update<'_>) -> Result<(), Error> {
        if self.state == WorkflowState::Canceled {
            return Err(Error::Canceled);
        }
        if self.history.len() >= MAX_HISTORY {
            return Err(Error::Limit);
        }
        let (control, next) = match update {
            Update::Cancel => ("cancel", WorkflowState::Canceled),
            Update::Pause if self.state == WorkflowState::Active => {
                ("pause", WorkflowState::Paused)
            }
            Update::Resume if self.state == WorkflowState::Paused => {
                ("resume", WorkflowState::Active)
            }
            Update::Pause | Update::Resume => return Err(Error::Control),
            Update::Role(..) if self.state == WorkflowState::Paused => return Err(Error::Paused),
            Update::Role(role, change, refs) => return self.apply_role(role, change, &refs),
        };
        let revision = self.history.len() + 1;
        // Reserve one event to resume or cancel a paused workflow.
        if revision == MAX_HISTORY && next == WorkflowState::Paused {
            return Err(Error::Limit);
        }
        self.state = next;
        self.history
            .push(json!({"revision": revision, "control": control}));
        Ok(())
    }

    fn apply_role(
        &mut self,
        role: &Role,
        change: Change<'_>,
        refs: &References<'_>,
    ) -> Result<(), Error> {
        let roles = &self.plan.roles;
        let index = roles
            .iter()
            .position(|r| r["role"] == role.id)
            .ok_or(Error::Transition)?;
        let from = roles[index]["state"].as_str().ok_or(Error::Invalid)?;
        let to = match (from, change) {
            ("pending", Change::Transition("running")) | ("failed", Change::Retry) => {
                if self.attempts[index] >= MAX_ATTEMPTS {
                    return Err(Error::Attempts);
                }
                let deps = roles[index]["depends_on"]
                    .as_array()
                    .ok_or(Error::Invalid)?;
                if !deps.iter().all(|dep| {
                    roles
                        .iter()
                        .any(|r| r["role"] == *dep && r["state"] == "passed")
                }) {
                    return Err(Error::Transition);
                }
                "running"
            }
            ("blocked", Change::Transition("running")) => "running",
            ("running", Change::Transition(to @ ("blocked" | "failed" | "passed"))) => to,
            _ => return Err(Error::Transition),
        };
        let revision = self.history.len() + 1;
        let mut event = json!({
            "revision": revision,
            "role": role.id,
            "from": from,
            "to": to,
        });
        if to == "passed"
            && self
                .evidence_required_from_revision
                .is_some_and(|start| revision >= start)
        {
            if refs.evidence.len() != role.gates.len() {
                return Err(Error::Invalid);
            }
            event["evidence"] = refs
                .evidence
                .iter()
                .map(|(n, id)| json!({"gate": n, "reference": id}))
                .collect();
            if !refs.artifacts.is_empty() {
                event["artifacts"] = refs
                    .artifacts
                    .iter()
                    .map(|(n, id)| json!({"deliverable": n, "reference": id}))
                    .collect();
            }
        } else if !refs.evidence.is_empty() || !refs.artifacts.is_empty() {
            return Err(Error::Invalid);
        }
        if to == "running" && from != "blocked" {
            self.attempts[index] += 1;
        }
        self.history.push(event);
        self.plan.roles[index]["state"] = json!(to);
        Ok(())
    }

    fn load(path: &Path) -> Result<(Self, Value), Error> {
        regular_file(path)?;
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        Self::replay(&bytes)
    }

    // Rebuilding the complete canonical snapshot checks the graph, every
    // event and the derived state, including duplicate keys.
    fn replay(bytes: &[u8]) -> Result<(Self, Value), Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::Invalid);
        }
        let raw: Value = serde_json::from_slice(bytes).map_err(|_| Error::Invalid)?;
        let events = raw["history"].as_array().ok_or(Error::Invalid)?;
        if events.len() > MAX_HISTORY {
            return Err(Error::Invalid);
        }
        let flags: Vec<_> = ROLES
            .iter()
            .filter_map(|r| r.flag)
            .filter(|flag| raw["signals"][signal(flag)] == true)
            .collect();
        let mut state = Self::new(&flags)?;
        let schema = raw["schema_version"].as_str().ok_or(Error::Invalid)?;
        state.evidence_required_from_revision = match schema {
            "1.0" => None,
            "1.1" | "1.2" | "1.3" | "1.4" | SCHEMA => {
                let start = raw["evidence_required_from_revision"]
                    .as_u64()
                    .ok_or(Error::Invalid)?;
                if !(1..=events.len().max(1) as u64).contains(&start) {
                    return Err(Error::Invalid);
                }
                Some(start as usize)
            }
            _ => return Err(Error::Invalid),
        };
        for (index, event) in events.iter().enumerate() {
            // Neither controls nor retries can appear in a 1.0 history prefix.
            let after_upgrade = state
                .evidence_required_from_revision
                .is_some_and(|start| index + 1 >= start);
            if let Some(control) = event.get("control") {
                if !supports_controls(schema) || !after_upgrade {
                    return Err(Error::Invalid);
                }
                let update = match control.as_str() {
                    Some("pause") => Update::Pause,
                    Some("resume") => Update::Resume,
                    Some("cancel") if supports_cancel(schema) => Update::Cancel,
                    _ => return Err(Error::Invalid),
                };
                state.apply(update).map_err(|_| Error::Invalid)?;
                continue;
            }
            let role = ROLES
                .iter()
                .find(|r| event["role"] == r.id)
                .ok_or(Error::Invalid)?;
            let to = event["to"].as_str().ok_or(Error::Invalid)?;
            let change = if supports_retries(schema)
                && after_upgrade
                && event["from"] == "failed"
                && to == "running"
            {
                Change::Retry
            } else {
                Change::Transition(to)
            };
            // The byte comparison below also checks order and exact field shape.
            let references = References::replay(event, role, schema).ok_or(Error::Invalid)?;
            state
                .apply(Update::Role(role, change, references))
                .map_err(|_| Error::Invalid)?;
        }
        let snapshot = state.snapshot(schema);
        if bytes != format!("{snapshot}\n").as_bytes() {
            return Err(Error::Invalid);
        }
        Ok((state, snapshot))
    }
}

pub(crate) fn report_from_bytes(bytes: &[u8]) -> Option<Value> {
    let (state, snapshot) = Workflow::replay(bytes).ok()?;
    Some(state.report(&snapshot["schema_version"]))
}

fn linked(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

fn regular_file(path: &Path) -> Result<(), Error> {
    let meta = path.symlink_metadata()?;
    if linked(&meta) || !meta.is_file() {
        return Err(Error::Io);
    }
    Ok(())
}

fn writer_lock(dir: &Path, init: bool) -> Result<File, Error> {
    let path = dir.join("workflow.lock");
    if !init {
        regular_file(&path)?;
    }
    let file = File::options()
        .read(true)
        .write(true)
        .create_new(init)
        .open(path)?;
    file.try_lock().map_err(|err| match err {
        TryLockError::WouldBlock => Error::Busy,
        TryLockError::Error(_) => Error::Io,
    })?;
    Ok(file)
}

// Caller holds the lock throughout load, revision check and publication.
// The next valid writer can reclaim a partial staging file after interruption.
fn publish(dir: &Path, state: Workflow) -> Result<Value, Error> {
    let snapshot = state.snapshot(SCHEMA);
    let data = format!("{snapshot}\n");
    if data.len() > MAX_BYTES {
        return Err(Error::Limit);
    }
    let stage = dir.join("workflow.tmp");
    match stage.symlink_metadata() {
        Ok(meta) if meta.is_file() && !linked(&meta) => fs::remove_file(&stage)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        _ => return Err(Error::Io),
    }
    let mut file = File::create_new(&stage)?;
    file.write_all(data.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(stage, dir.join("workflow.json"))?;
    Ok(snapshot)
}

fn execute(args: &[&str]) -> Result<Value, Error> {
    let ["workflow", command, name, rest @ ..] = args else {
        return Err(Error::Usage);
    };
    if name.is_empty() || name.starts_with('-') {
        return Err(Error::Usage);
    }
    // Strip trailing separators and "." before inspecting the final component.
    let normalized: std::path::PathBuf = Path::new(name).components().collect();
    let dir = normalized.as_path();
    #[cfg(windows)]
    if let Some(std::path::Component::Prefix(prefix)) = dir.components().next()
        && !matches!(prefix.kind(), std::path::Prefix::Disk(_))
    {
        return Err(Error::Usage);
    }
    if *command == "init" {
        let state = Workflow::new(rest)?;
        fs::create_dir(dir)?;
        let _lock = writer_lock(dir, true)?;
        return publish(dir, state);
    }
    let find_role = |id: &str| ROLES.iter().find(|r| r.id == id).ok_or(Error::Usage);
    let request = match (*command, rest) {
        ("status" | "report", []) => None,
        ("pause", ["--revision", n]) => Some((Update::Pause, n)),
        ("resume", ["--revision", n]) => Some((Update::Resume, n)),
        ("cancel", ["--revision", n]) => Some((Update::Cancel, n)),
        ("retry", [role, "--revision", n]) => Some((
            Update::Role(find_role(role)?, Change::Retry, References::default()),
            n,
        )),
        ("transition", [role, to, "--revision", n, args @ ..])
            if matches!(*to, "running" | "blocked" | "failed" | "passed") =>
        {
            let role = find_role(role)?;
            let refs = match *to {
                "passed" => References::parse(args, role).ok_or(Error::Usage)?,
                _ if args.is_empty() => References::default(),
                _ => return Err(Error::Usage),
            };
            Some((Update::Role(role, Change::Transition(to), refs), n))
        }
        _ => return Err(Error::Usage),
    };
    let change = if let Some((update, n)) = request {
        let revision = n.parse::<usize>().map_err(|_| Error::Usage)?;
        if revision > MAX_HISTORY || revision.to_string() != *n {
            return Err(Error::Usage);
        }
        Some((update, revision))
    } else {
        None
    };
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || linked(&meta) {
        return Err(Error::Io);
    }
    let path = dir.join("workflow.json");
    let Some((update, revision)) = change else {
        let (state, snapshot) = Workflow::load(&path)?;
        return Ok(if *command == "report" {
            state.report(&snapshot["schema_version"])
        } else {
            snapshot
        });
    };
    let _lock = writer_lock(dir, false)?;
    let (mut state, _) = Workflow::load(&path)?;
    if state.history.len() != revision {
        return Err(Error::Revision);
    }
    state
        .evidence_required_from_revision
        .get_or_insert(revision + 1);
    state.apply(update)?;
    publish(dir, state)
}

pub(crate) fn run(args: &[&str]) -> Result<Value, Report> {
    execute(args).map_err(Error::report)
}
