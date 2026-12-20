//! Local workspace resolution. No registry, scripts, or code execution.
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

struct Package {
    name: String,
    targets: BTreeSet<String>,
    deps: BTreeSet<String>,
    entry: String,
    source: String,
    record: Value,
}

fn load(root: &Path, dependency: Option<&str>) -> Result<Package> {
    let prefix = dependency
        .map(|n| format!("packages/{n}/"))
        .unwrap_or_default();
    let file = format!("{prefix}aion.toml");
    let raw = read(root, &file, 65536)?;
    let bad = || invalid(&file, "E-MANIFEST-001", "Invalid local package manifest");
    let mut doc: Value = toml::from_str(&raw).map_err(|_| bad())?;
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
    let name = doc["package"]["name"].as_str().ok_or_else(bad)?;
    if !super::valid_name(name) || dependency.is_some_and(|n| n != name) {
        return Err(bad());
    }
    let kind = doc["project"]["kind"].as_str().ok_or_else(bad)?;
    let entry = match kind {
        "cli" if dependency.is_none() => "src/main.aion",
        "lib" => "src/lib.aion",
        _ => return Err(bad()),
    };
    let target_list = doc["products"][kind]["targets"]
        .as_array()
        .ok_or_else(bad)?;
    let mut targets = BTreeSet::new();
    for t in target_list {
        let t = t.as_str().ok_or_else(bad)?;
        if !matches!(t, "linux-x86_64" | "wasm32-wasip1") || !targets.insert(t.to_owned()) {
            return Err(bad());
        }
    }
    if targets.is_empty()
        || (kind == "cli" && target_list != &[json!("linux-x86_64")])
        || doc
            != json!({"schema_version":"1.0","package":{"name":name,"version":"0.1.0","edition":"v0"},
        "project":{"kind":kind},"products":{(kind):{"kind":kind,"entry":entry,"targets":target_list}}})
    {
        return Err(bad());
    }
    let entry = format!("{prefix}{entry}");
    let source = read(root, &entry, LIMIT)?;
    let hash = |s: &str| format!("{:x}", Sha256::digest(s.as_bytes()));
    let deps: BTreeSet<String> = deps.keys().cloned().collect();
    let record = json!({"name":name,"version":"0.1.0","manifest":file,"entry":entry,
        "targets":targets,"dependencies":deps,"manifest_sha256":hash(&raw),"source_sha256":hash(&source)});
    Ok(Package {
        name: name.into(),
        targets,
        deps,
        entry,
        source,
        record,
    })
}

fn resolve(root: &Path) -> Result<(String, bool)> {
    let first = load(root, None)?;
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
            if !p.targets.is_subset(&packages[dep].targets) {
                return Err(invalid(
                    &p.entry,
                    "E-IMPORT-003",
                    &format!("Dependency {dep} lacks a required target"),
                ));
            }
        }
        let module = m1::parse(&p.source).map_err(|d| errors(&p.entry, vec![d]))?;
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
    let records: Vec<_> = packages.values().map(|p| &p.record).collect();
    let lock = json!({"lock_version":1,"root":name,"packages":records});
    Ok((format!("{lock:#}\n"), packages.len() > 1))
}
fn errors(file: &str, ds: Vec<aion_syntax::Diagnostic>) -> Report {
    Report {
        status: 1,
        diagnostics: ds.into_iter().map(|d| diagnostic(file, d)).collect(),
    }
}

pub(super) fn run(dir: &Path, write: bool, locked: bool) -> Result<Report> {
    let root = dir.canonicalize().map_err(|_| io("aion.toml"))?;
    let (expected, required) = resolve(&root)?;
    let path = root.join("aion.lock");
    let exists = path.try_exists().map_err(|_| io("aion.lock"))? || path.is_symlink();
    if exists && read(&root, "aion.lock", LIMIT)? == expected {
        return Ok(Report::ok());
    }
    if !write {
        if !exists && !required && !locked {
            return Ok(Report::ok());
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
    Ok(Report::ok())
}
