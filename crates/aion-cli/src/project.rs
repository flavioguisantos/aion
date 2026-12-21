//! Local workspace resolution. No registry, scripts, or code execution.
pub(super) mod release;
pub(super) mod server;
use super::{LIMIT, Report, diagnostic};
use aion_syntax::{check_with_dependencies, m1};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Report>;

/// The experimental build catalog. No host probing or project resolution.
pub(crate) fn targets() -> impl Iterator<Item = (&'static str, Value)> {
    let linux = server::targets().map(|(id, triple)| {
        (id, json!({
            "schema_version":"1.0", "target_id":id, "target_triple":triple,
            "host_constraints":[id], "sdk_requirements":["Rust 1.90.0", "GNU linker and sysroot"],
            "capabilities_supported":["network_listen","worker_store","metrics_listen","pod_ipv4"],
            "status":"experimental"
        }))
    });
    linux.chain([(release::WASI, json!({
        "schema_version":"1.0", "target_id":release::WASI, "target_triple":release::WASI,
        "host_constraints":["linux-x86_64"], "sdk_requirements":["Rust 1.90.0 with wasm32-wasip1", "Node.js"],
        "capabilities_supported":[], "status":"experimental"
    }))])
}

fn invalid(file: &str, code: &str, message: &str) -> Report {
    Report::fail(
        1,
        code,
        Some(file),
        message,
        "Review the project and its local dependencies",
    )
}
fn io(file: &str) -> Report {
    Report::fail(
        3,
        "E-IO-003",
        Some(file),
        "Cannot access project file",
        "Check file type, size and permissions",
    )
}

// All names are validated before joining. Reject links at every path component.
fn read(root: &Path, relative: &str, limit: u64) -> Result<String> {
    let mut path = root.to_owned();
    for part in relative.split('/') {
        path.push(part);
        let meta = fs::symlink_metadata(&path).map_err(|_| io(relative))?;
        if meta.is_symlink() || !(meta.is_file() || meta.is_dir()) {
            return Err(io(relative));
        }
        #[cfg(windows)]
        if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 {
            return Err(io(relative));
        }
    }
    if !path.is_file() || !path.canonicalize().is_ok_and(|p| p.starts_with(root)) {
        return Err(io(relative));
    }
    let mut data = String::new();
    fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_string(&mut data))
        .map_err(|_| io(relative))?;
    if data.len() as u64 > limit {
        return Err(io(relative));
    }
    Ok(data.replace("\r\n", "\n"))
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Profile {
    Core,
    Alloc,
    Std,
}

struct Manifest {
    server: Option<server::Config>,
    profile: Profile,
    kind: &'static str,
    name: String,
    targets: BTreeSet<String>,
    deps: BTreeSet<String>,
    entry: &'static str,
}

struct Package {
    server: Option<server::Config>,
    profile: Profile,
    cli: bool,
    name: String,
    targets: BTreeSet<String>,
    deps: BTreeSet<String>,
    entry: String,
    source: String,
    record: Value,
}

pub(crate) const MANIFEST_LIMIT: u64 = 65_536;

/// Summarize declarations without resolving sources or dependencies.
pub(crate) fn manifest_summary(raw: &str) -> Option<Value> {
    let m = parse_manifest(raw, "aion.toml", None).ok()?;
    let profile = match m.profile {
        Profile::Core => "core",
        Profile::Alloc => "alloc",
        Profile::Std => "std",
    };
    Some(json!({
        "schema_version":"1.0", "name":m.name, "version":"0.1.0", "edition":"v0",
        "kind":m.kind, "profile":profile, "entry":m.entry, "targets":m.targets,
        "dependencies":m.deps
    }))
}

fn parse_manifest(raw: &str, file: &str, dependency: Option<&str>) -> Result<Manifest> {
    let bad = || invalid(file, "E-MANIFEST-001", "Invalid local package manifest");
    let mut doc: Value = toml::from_str(raw).map_err(|_| bad())?;
    let table = doc.as_object_mut().ok_or_else(bad)?;
    let deps = table.remove("dependencies").unwrap_or_else(|| json!({}));
    let deps = deps.as_object().ok_or_else(bad)?;
    if deps.len() > 63 {
        return Err(bad());
    }
    for (key, spec) in deps {
        if !super::valid_name(key)
            || key.contains('-')
            || *spec != json!({"path":format!("packages/{key}"),"version":"0.1.0"})
        {
            return Err(bad());
        }
    }
    let profile = match doc
        .get_mut("project")
        .and_then(Value::as_object_mut)
        .ok_or_else(bad)?
        .remove("profile")
    {
        None => Profile::Std,
        Some(v) => match v.as_str() {
            Some("core") => Profile::Core,
            Some("alloc") => Profile::Alloc,
            Some("std") => Profile::Std,
            _ => return Err(bad()),
        },
    };
    let server = if doc["project"]["kind"] == "server" {
        if dependency.is_some() || profile != Profile::Std {
            return Err(bad());
        }
        let config = server::extract(&mut doc)?;
        if config.cart {
            if deps.len() != 1 || !deps.contains_key("pricing") {
                return Err(bad());
            }
        } else if !deps.is_empty() {
            return Err(bad());
        }
        Some(config)
    } else {
        None
    };
    let name = doc["package"]["name"].as_str().ok_or_else(bad)?;
    if !super::valid_name(name) || dependency.is_some_and(|n| n != name) {
        return Err(bad());
    }
    let (kind, entry) = match doc["project"]["kind"].as_str() {
        Some("cli") if dependency.is_none() => ("cli", "src/main.aion"),
        Some("server") if dependency.is_none() => ("server", "src/main.aion"),
        Some("lib") => ("lib", "src/lib.aion"),
        _ => return Err(bad()),
    };
    let target_list = doc["products"][kind]["targets"]
        .as_array()
        .ok_or_else(bad)?;
    let mut targets = BTreeSet::new();
    for t in target_list {
        let t = t.as_str().ok_or_else(bad)?;
        let supported =
            matches!(t, "linux-x86_64" | release::WASI) || (kind != "cli" && t == "linux-arm64");
        if !supported || !targets.insert(t.to_owned()) {
            return Err(bad());
        }
    }
    if targets.is_empty()
        || doc
            != json!({"schema_version":"1.0","package":{"name":name,"version":"0.1.0","edition":"v0"},
        "project":{"kind":kind},"products":{(kind):{"kind":kind,"entry":entry,"targets":target_list}}})
    {
        return Err(bad());
    }
    Ok(Manifest {
        server,
        profile,
        kind,
        name: name.into(),
        targets,
        deps: deps.keys().cloned().collect(),
        entry,
    })
}

fn load(root: &Path, dependency: Option<&str>) -> Result<Package> {
    let prefix = dependency
        .map(|n| format!("packages/{n}/"))
        .unwrap_or_default();
    let file = format!("{prefix}aion.toml");
    let raw = read(root, &file, MANIFEST_LIMIT)?;
    let Manifest {
        server,
        profile,
        kind,
        name,
        targets,
        deps,
        entry,
    } = parse_manifest(&raw, &file, dependency)?;
    let entry = format!("{prefix}{entry}");
    let source = read(root, &entry, LIMIT)?;
    let hash = |s: &str| format!("{:x}", Sha256::digest(s.as_bytes()));
    let record = json!({"name":name,"version":"0.1.0","manifest":file,"entry":entry,
        "targets":targets,"dependencies":deps,"manifest_sha256":hash(&raw),"source_sha256":hash(&source)});
    Ok(Package {
        server,
        profile,
        cli: kind == "cli",
        name,
        targets,
        deps,
        entry,
        source,
        record,
    })
}

struct Resolution {
    server: Option<server::Checked>,
    tests: Option<String>,
    lock: String,
    required: bool,
    program: Option<aion_ir::Function>,
}
fn resolve(root: &Path, target: Option<&str>) -> Result<Resolution> {
    let first = load(root, None)?;
    if let Some(target) = target
        && (!first.cli || first.profile != Profile::Std || !first.targets.contains(target))
    {
        return Err(invalid(
            "aion.toml",
            "E-TARGET-001",
            "Choose a declared target of a std CLI product",
        ));
    }
    let name = first.name.clone();
    let mut pending = first.deps.clone();
    let mut bytes = first.source.len();
    let mut packages = BTreeMap::from([(name.clone(), first)]);
    while let Some(next) = pending.pop_first() {
        if packages.contains_key(&next) {
            continue;
        }
        if packages.len() >= 64 {
            return Err(invalid(
                "aion.toml",
                "E-PACKAGE-001",
                "Package limit exceeded",
            ));
        }
        let package = load(root, Some(&next))?;
        bytes += package.source.len();
        if bytes > 8 * LIMIT as usize {
            return Err(invalid(
                "aion.toml",
                "E-PACKAGE-001",
                "Source budget exceeded",
            ));
        }
        pending.extend(package.deps.iter().cloned());
        packages.insert(next, package);
    }
    let mut modules = BTreeMap::new();
    for (id, p) in &packages {
        for dep in &p.deps {
            if p.profile < packages[dep].profile {
                return Err(invalid(
                    &p.entry,
                    "E-PROFILE-001",
                    &format!("{id} cannot depend on the higher profile of {dep}"),
                ));
            }
            if !p.targets.is_subset(&packages[dep].targets) {
                return Err(invalid(
                    &p.entry,
                    "E-IMPORT-003",
                    &format!("Dependency {dep} lacks a required target"),
                ));
            }
        }
        let module = m1::parse(&p.source).map_err(|d| errors(&p.entry, vec![d]))?;
        if p.profile != Profile::Std && module.functions.iter().any(|f| !f.effects.is_empty()) {
            return Err(invalid(
                &p.entry,
                "E-PROFILE-002",
                "External effects require std",
            ));
        }
        if module.name.text != id.replace('-', "_") {
            return Err(invalid(
                &p.entry,
                "E-PACKAGE-002",
                "Module name differs from package name",
            ));
        }
        modules.insert(id.as_str(), module);
    }
    let mut checked = BTreeSet::new();
    while checked.len() < packages.len() {
        let before = checked.len();
        for (id, p) in &packages {
            if checked.contains(id) || !p.deps.is_subset(&checked) {
                continue;
            }
            let deps = p
                .deps
                .iter()
                .map(|n| (n.as_str(), &modules[n.as_str()]))
                .collect();
            check_with_dependencies(&modules[id.as_str()], &deps)
                .map_err(|ds| errors(&p.entry, ds))?;
            checked.insert(id.clone());
        }
        if before == checked.len() {
            return Err(invalid("aion.toml", "E-PACKAGE-003", "Dependency cycle"));
        }
    }
    let server = packages[&name]
        .server
        .as_ref()
        .map(|config| {
            config.emit(
                &modules[name.as_str()],
                &packages[&name].source,
                packages.get("pricing"),
            )
        })
        .transpose()?;
    let records: Vec<_> = packages.values().map(|p| &p.record).collect();
    let mut lock = json!({"lock_version":1,"root":name,"packages":records});
    let suite = root.join(release::SUITE);
    let tests = if suite.try_exists().map_err(|_| io(release::SUITE))? || suite.is_symlink() {
        let text = read(root, release::SUITE, 65536)?;
        lock["tests_sha256"] = json!(release::hash(text.as_bytes()));
        Some(text)
    } else {
        None
    };
    let program = if target.is_some() {
        Some(
            aion_ir::link(&modules, &name)
                .map_err(|e| invalid(&packages[&name].entry, "E-LINK-001", &e.code))?,
        )
    } else {
        None
    };
    Ok(Resolution {
        server,
        tests,
        lock: format!("{lock:#}\n"),
        required: packages.len() > 1,
        program,
    })
}
fn errors(file: &str, ds: Vec<aion_syntax::Diagnostic>) -> Report {
    Report {
        status: 1,
        diagnostics: ds.into_iter().map(|d| diagnostic(file, d)).collect(),
    }
}

pub(super) fn run(dir: &Path, write: bool, locked: bool) -> Result<Report> {
    let root = dir.canonicalize().map_err(|_| io("aion.toml"))?;
    let graph = resolve(&root, None)?;
    verify_lock(&root, &graph, write, locked)?;
    Ok(Report::ok())
}

pub(super) fn probe(dir: &Path, target: &str, action: &[&str]) -> Result<Report> {
    let root = dir.canonicalize().map_err(|_| io("aion.toml"))?;
    let graph = resolve(&root, Some(target))?;
    verify_lock(&root, &graph, false, true)?;
    let program = graph
        .program
        .ok_or_else(|| invalid("aion.toml", "E-LINK-001", "Missing program"))?;
    let usage = || {
        Report::fail(
            2,
            "E-USAGE-001",
            None,
            "Invalid probe arguments",
            super::HELP,
        )
    };
    match action {
        ["emit"] => print!(
            "{}",
            program.emit_adapter(target).map_err(|e| invalid(
                "aion.toml",
                "E-LINK-001",
                &e.code
            ))?
        ),
        ["eval", args @ ..] => {
            let args = args
                .iter()
                .map(|s| s.parse::<i32>())
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|_| usage())?;
            match program.evaluate(&args) {
                Ok(value) => println!("{value}"),
                Err(e) if e.code == "E-OVERFLOW" || e.code.starts_with("E-DOMAIN-") => {
                    println!("{}", e.code)
                }
                Err(_) => return Err(usage()),
            }
        }
        _ => return Err(usage()),
    }
    Ok(Report::ok())
}

pub(super) fn test(dir: &Path, target: &str) -> Result<Value> {
    let root = dir.canonicalize().map_err(|_| io("aion.toml"))?;
    if load(&root, None)?.server.is_some() {
        server::run(&root, target, server::Mode::Test)
    } else {
        release::run(&root, target, false)
    }
}

fn verify_lock(root: &Path, graph: &Resolution, write: bool, locked: bool) -> Result<()> {
    let expected = &graph.lock;
    let path = root.join("aion.lock");
    let exists = path.try_exists().map_err(|_| io("aion.lock"))? || path.is_symlink();
    if exists && read(root, "aion.lock", LIMIT)? == *expected {
        return Ok(());
    }
    if !write {
        if !exists && !graph.required && !locked {
            return Ok(());
        }
        return Err(Report::fail(
            1,
            "E-LOCK-001",
            Some("aion.lock"),
            "Missing or stale lockfile",
            "Review inputs and run aion lock <directory>",
        ));
    }
    let temp = root.join(format!(".aion.lock.{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&temp).map_err(|_| io("aion.lock"))?;
    let result = file
        .write_all(expected.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    if result.and_then(|_| fs::rename(&temp, path)).is_err() {
        let _ = fs::remove_file(temp);
        return Err(io("aion.lock"));
    }
    Ok(())
}
