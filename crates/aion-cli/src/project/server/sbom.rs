//! Deterministic dependency inventory for the locked server build inputs.
use super::{
    MANIFEST, RUNTIME_LIB, RUNTIME_LOCK, RUNTIME_WORKER, Result, audit, hash, invalid, io, resolve,
    verify_lock,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, io::Read, path::Path};

pub(crate) fn run(dir: &Path, check: Option<&Path>) -> Result<String> {
    let root = dir.canonicalize().map_err(|_| io(MANIFEST))?;
    let graph = resolve(&root, None)?;
    let Some(server) = &graph.server else {
        return Err(invalid(
            MANIFEST,
            "E-SERVER-001",
            "Expected a server project",
        ));
    };
    verify_lock(&root, &graph, false, true)?;
    let document = generate(&graph.lock, &audit::runtime()?, server.target.id)?;
    if let Some(path) = check {
        let failed = || io("sbom.cdx.json");
        if !path.symlink_metadata().map_err(|_| failed())?.is_file() {
            return Err(failed());
        }
        let mut bytes = Vec::new();
        fs::File::open(path)
            .and_then(|file| file.take(document.len() as u64 + 1).read_to_end(&mut bytes))
            .map_err(|_| failed())?;
        if bytes != document.as_bytes() {
            return Err(invalid(
                "sbom.cdx.json",
                "E-SBOM-001",
                "SBOM differs from the locked server inventory",
            ));
        }
        return Ok(format!(
            "{}\n",
            json!({"schema_version":"1.0","scope":"sbom-check",
            "sbom_sha256":hash(&bytes),"verified":false})
        ));
    }
    Ok(document)
}

pub(super) fn generate(lock: &str, runtime: &Value, target: &str) -> Result<String> {
    let bad = || invalid(MANIFEST, "E-SBOM-002", "Incomplete server dependency graph");
    let project: Value = serde_json::from_str(lock).map_err(|_| bad())?;
    let cargo: Value = toml::from_str(RUNTIME_LOCK).map_err(|_| bad())?;
    let mut components = BTreeMap::new();
    let mut edges = BTreeMap::new();
    let root = format!("aion:{}", project["root"].as_str().ok_or_else(bad)?);
    // Both resolvers require exactly one version per package name in each namespace.
    for (namespace, graph, key) in [("aion", &project, "packages"), ("cargo", &cargo, "package")] {
        for package in graph[key].as_array().ok_or_else(bad)? {
            let name = package["name"].as_str().ok_or_else(bad)?;
            let version = package["version"].as_str().ok_or_else(bad)?;
            let id = format!("{namespace}:{name}");
            let mut item = json!({"bom-ref":id,"name":name,"version":version,
                "type": if id == root {"application"} else {"library"}});
            if namespace == "aion" {
                item["properties"] = json!([
                    {"name":"aion:manifest:sha256","value":package["manifest_sha256"]},
                    {"name":"aion:source:sha256","value":package["source_sha256"]}
                ]);
            } else if name == "aion-server" {
                let digest = |s: &str| hash(s.replace("\r\n", "\n").as_bytes());
                item["properties"] = json!([
                    {"name":"aion:manifest:sha256","value":runtime["manifest_sha256"]},
                    {"name":"aion:lib.rs:sha256","value":digest(RUNTIME_LIB)},
                    {"name":"aion:worker.rs:sha256","value":digest(RUNTIME_WORKER)}
                ]);
            } else {
                let reviewed = runtime["crates"]
                    .as_array()
                    .ok_or_else(bad)?
                    .iter()
                    .find(|c| c["name"] == name && c["version"] == version)
                    .ok_or_else(bad)?;
                item["purl"] = json!(format!("pkg:cargo/{name}@{}", version.replace('+', "%2B")));
                item["hashes"] = json!([{"alg":"SHA-256","content":reviewed["sha256"]}]);
                item["licenses"] = json!([{"expression":reviewed["license"]}]);
            }
            let mut children = Vec::new();
            if let Some(list) = package.get("dependencies") {
                for child in list.as_array().ok_or_else(bad)? {
                    children.push(format!("{namespace}:{}", child.as_str().ok_or_else(bad)?));
                }
            }
            if id == root {
                children.push("cargo:aion-server".to_owned());
            }
            children.sort();
            if components.insert(id.clone(), item).is_some() {
                return Err(bad());
            }
            edges.insert(id, children);
        }
    }
    if edges
        .values()
        .flatten()
        .any(|key| !components.contains_key(key))
    {
        return Err(bad());
    }
    let application = components.remove(&root).ok_or_else(bad)?;
    let dependencies: Vec<_> = edges
        .into_iter()
        .map(|(id, children)| json!({"ref":id,"dependsOn":children}))
        .collect();
    let doc = json!({
        "$schema":"http://cyclonedx.org/schema/bom-1.6.schema.json",
        "bomFormat":"CycloneDX","specVersion":"1.6","version":1,
        "metadata":{"component":application,"properties":[
            {"name":"aion:target","value":target},
            {"name":"aion:scope","value":"locked-build-inputs"},
            {"name":"aion:lock:sha256","value":hash(lock.as_bytes())},
            {"name":"aion:cargo-lock:sha256","value":runtime["lock_sha256"]}
        ]},
        "components":components.into_values().collect::<Vec<_>>(),
        "dependencies":dependencies
    });
    Ok(format!("{doc}\n"))
}
