"""Independently reconcile the generated SBOM with both lockfiles."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib


def check(ok, message):
    if not ok:
        raise AssertionError(message)


def main(binary):
    server = Path(__file__).resolve().parents[1] / "crates/aion-server"
    command = [binary, "sbom", "shop"]
    data = subprocess.check_output(command + ["--json"])
    check(data == subprocess.check_output(command), "Nondeterministic output")
    lock = Path("shop/aion.lock").read_text(encoding="utf-8")
    project = json.loads(lock)
    manifest = (server / "Cargo.lock").read_text(encoding="utf-8")
    cargo = tomllib.loads(manifest)
    licenses = json.loads((server / "review.json").read_bytes())["licenses"]
    doc = json.loads(data)
    check((doc["bomFormat"], doc["specVersion"]) == ("CycloneDX", "1.6"), "format")
    properties = {p["name"]: p["value"] for p in doc["metadata"]["properties"]}
    check(properties["aion:lock:sha256"] == sha256(lock.encode()).hexdigest(), "project digest")
    check(properties["aion:cargo-lock:sha256"] == sha256(manifest.encode()).hexdigest(), "runtime digest")
    root = doc["metadata"]["component"]
    check(root["name"] == project["root"] and root["type"] == "application", root)
    items = [root, *doc["components"]]
    by_id = {item["bom-ref"]: item for item in items}
    edges = {item["ref"]: item["dependsOn"] for item in doc["dependencies"]}
    count = len(project["packages"]) + len(cargo["package"])
    check(len(items) == len(by_id) == len(edges) == len(doc["dependencies"]) == count, "coverage")
    for prefix, packages in [("aion:", project["packages"]), ("cargo:", cargo["package"])]:
        for package in packages:
            name = package["name"]
            key = prefix + name
            item = by_id[key]
            check(item["name"] == name and item["version"] == package["version"], key)
            expected = [prefix + dep for dep in package.get("dependencies", [])]
            if key == root["bom-ref"]:
                expected.append("cargo:aion-server")
            check(sorted(expected) == edges[key] and all(dep in by_id for dep in expected), key)
            if "checksum" in package:
                check(item["hashes"] == [{"alg": "SHA-256", "content": package["checksum"]}], key)
                check(item["licenses"] == [{"expression": licenses[name]}], key)
                check(item["purl"] == f"pkg:cargo/{name}@" + package["version"].replace("+", "%2B"), key)
            if prefix == "aion:":
                props = {p["name"]: p["value"] for p in item["properties"]}
                for field in ["source", "manifest"]:
                    check(props[f"aion:{field}:sha256"] == package[field + "_sha256"], key)
    with tempfile.TemporaryDirectory() as tmp:
        file = Path(tmp) / "inventory.json"
        file.write_bytes(data)
        verify = command + ["--check", file, "--json"]
        report = json.loads(subprocess.check_output(verify))
        check(report["sbom_sha256"] == sha256(data).hexdigest() and not report["verified"], report)
        doc["dependencies"].pop()
        file.write_text(json.dumps(doc, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
        result = subprocess.run(verify, capture_output=True, timeout=10)
        check(result.returncode == 1 and json.loads(result.stdout)["diagnostics"][0]["code"]
              == "E-SBOM-001", result)
    check(not Path("shop/out").exists(), "SBOM command wrote build artifacts")
    print(f"SBOM graph and tampering checks passed for {count} components")


if __name__ == "__main__":
    main(sys.argv[1])
