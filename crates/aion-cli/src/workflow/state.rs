use super::{Plan, ROLES, select, signal};
use crate::Report;
use serde_json::{Value, json};
use std::{
    fs::{self, File, Metadata, TryLockError},
    io::{self, Read, Write},
    path::Path,
};

const MAX_HISTORY: usize = 256;
const MAX_BYTES: usize = 65_536;

enum Error {
    Usage,
    Io,
    Invalid,
    Busy,
    Revision,
    Transition,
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
            Self::Transition => (
                1,
                "E-WORKFLOW-TRANSITION",
                "Transition is unavailable",
                "Check the role state and whether all selected dependencies passed.",
            ),
            Self::Limit => (
                1,
                "E-WORKFLOW-LIMIT",
                "Workflow history is full",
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

struct Workflow {
    plan: Plan,
    history: Vec<Value>,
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
            history: Vec::new(),
        })
    }

    fn snapshot(&self) -> Value {
        json!({
            "schema_version": "1.0",
            "scope": "workflow.state",
            "manual_only": true,
            "permissions": [],
            "signals": self.plan.signals,
            "roles": self.plan.roles,
            "revision": self.history.len(),
            "history": self.history,
        })
    }

    fn apply(&mut self, role: &str, to: &str) -> Result<(), Error> {
        if self.history.len() >= MAX_HISTORY {
            return Err(Error::Limit);
        }
        let roles = &self.plan.roles;
        let index = roles
            .iter()
            .position(|r| r["role"] == role)
            .ok_or(Error::Transition)?;
        let from = roles[index]["state"].as_str().ok_or(Error::Invalid)?;
        match (from, to) {
            ("pending", "running") => {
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
            }
            ("blocked", "running") | ("running", "blocked" | "failed" | "passed") => {}
            _ => return Err(Error::Transition),
        }
        self.history.push(json!({
            "revision": self.history.len() + 1,
            "role": role,
            "from": from,
            "to": to,
        }));
        self.plan.roles[index]["state"] = json!(to);
        Ok(())
    }

    // Only replay inputs from disk. Rebuilding the complete canonical snapshot
    // checks the graph, every event and the derived state, including duplicate keys.
    fn load(path: &Path) -> Result<Self, Error> {
        regular_file(path)?;
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_BYTES {
            return Err(Error::Invalid);
        }
        let raw: Value = serde_json::from_slice(&bytes).map_err(|_| Error::Invalid)?;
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
        for event in events {
            let role = event["role"].as_str().ok_or(Error::Invalid)?;
            let to = event["to"].as_str().ok_or(Error::Invalid)?;
            state.apply(role, to).map_err(|_| Error::Invalid)?;
        }
        if bytes != format!("{}\n", state.snapshot()).as_bytes() {
            return Err(Error::Invalid);
        }
        Ok(state)
    }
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
    let snapshot = state.snapshot();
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
    let change = match (*command, rest) {
        ("status", []) => None,
        ("transition", [role, to, "--revision", n])
            if ROLES.iter().any(|r| r.id == *role)
                && matches!(*to, "running" | "blocked" | "failed" | "passed") =>
        {
            let revision = n.parse::<usize>().map_err(|_| Error::Usage)?;
            if revision > MAX_HISTORY || revision.to_string() != *n {
                return Err(Error::Usage);
            }
            Some((*role, *to, revision))
        }
        _ => return Err(Error::Usage),
    };
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || linked(&meta) {
        return Err(Error::Io);
    }
    let path = dir.join("workflow.json");
    let Some((role, to, revision)) = change else {
        return Ok(Workflow::load(&path)?.snapshot());
    };
    let _lock = writer_lock(dir, false)?;
    let mut state = Workflow::load(&path)?;
    if state.history.len() != revision {
        return Err(Error::Revision);
    }
    state.apply(role, to)?;
    publish(dir, state)
}

pub(crate) fn run(args: &[&str]) -> Result<Value, Report> {
    execute(args).map_err(Error::report)
}
