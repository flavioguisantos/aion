//! Read-only checks over the same server inputs used by the development build.
use super::{
    MANIFEST, RUNTIME_LOCK, RUNTIME_MANIFEST, Result, TARGET, hash, invalid, io, resolve,
    verify_lock,
};
use serde_json::{Value, json};
use std::path::Path;

const REVIEW: &str = include_str!("../../../../aion-server/review.json");
const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

pub(super) fn runtime() -> Result<Value> {
    inventory(RUNTIME_MANIFEST, RUNTIME_LOCK, REVIEW)
}

fn inventory(manifest: &str, lock: &str, review: &str) -> Result<Value> {
    let blocked = || {
        invalid(
            "aion-server/review.json",
            "E-AUDIT-001",
            "Embedded runtime dependency review missing or stale",
        )
    };
    let manifest_hash = hash(manifest.replace("\r\n", "\n").as_bytes());
    let lock_hash = hash(lock.replace("\r\n", "\n").as_bytes());
    let baseline: Value = serde_json::from_str(review).map_err(|_| blocked())?;
    if baseline["Cargo.toml"] != manifest_hash || baseline["Cargo.lock"] != lock_hash {
        return Err(blocked());
    }
    let mut licenses = baseline["licenses"]
        .as_object()
        .ok_or_else(blocked)?
        .clone();
    let graph: Value = toml::from_str(lock).map_err(|_| blocked())?;
    let mut crates = Vec::new();
    for package in graph["package"].as_array().ok_or_else(blocked)? {
        let name = package["name"].as_str().ok_or_else(blocked)?;
        if name == "aion-server" && package.get("source").is_none() {
            continue;
        }
        let license = licenses.remove(name).ok_or_else(blocked)?;
        let checksum = package["checksum"].as_str().ok_or_else(blocked)?;
        if package["source"] != REGISTRY
            || checksum.len() != 64
            || !checksum.bytes().all(|b| b.is_ascii_hexdigit())
            || license.as_str().is_none_or(|s| s.trim().is_empty())
        {
            return Err(blocked());
        }
        crates.push(
            json!({"name":name,"version":package["version"],"sha256":checksum,"license":license}),
        );
    }
    if crates.is_empty() || !licenses.is_empty() {
        return Err(blocked());
    }
    Ok(
        json!({"registry":REGISTRY, "manifest_sha256":manifest_hash,"lock_sha256":lock_hash,"crates":crates}),
    )
}

pub(crate) fn audit(dir: &Path, index: Option<&Path>) -> Result<Value> {
    let root = dir.canonicalize().map_err(|_| io(MANIFEST))?;
    let graph = resolve(&root, None)?;
    let server = graph
        .server
        .as_ref()
        .ok_or_else(|| invalid(MANIFEST, "E-SERVER-001", "Expected a server project"))?;
    verify_lock(&root, &graph, false, true)?;
    let lock: Value = serde_json::from_str(&graph.lock).map_err(|_| io("aion.lock"))?;
    let runtime = runtime()?;
    let (version, scan) = match index {
        Some(path) => ("1.1", super::osv::scan(path, &runtime)?),
        None => ("1.0", json!("not_run")),
    };
    Ok(json!({
        "schema_version":version,"scope":"server-audit","target":TARGET,"verified":false,
        "vulnerability_scan":scan, "lock_sha256":hash(graph.lock.as_bytes()),
        "root":lock["root"],"packages":lock["packages"],
        "capabilities":server.capabilities,"runtime":runtime
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_review_for_every_runtime_dependency() {
        let mut missing: Value = serde_json::from_str(REVIEW).unwrap();
        missing["licenses"].as_object_mut().unwrap().remove("hyper");
        for (manifest, lock, review) in [
            ("changed", RUNTIME_LOCK, REVIEW),
            (RUNTIME_MANIFEST, "changed", REVIEW),
            (RUNTIME_MANIFEST, RUNTIME_LOCK, &missing.to_string()),
        ] {
            let Err(error) = inventory(manifest, lock, review) else {
                panic!("stale review accepted")
            };
            assert_eq!(error.diagnostics[0]["code"], "E-AUDIT-001");
        }
    }
}
