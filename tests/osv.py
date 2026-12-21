"""Offline CLI contract tests using artificial advisories."""
from datetime import datetime, timedelta, timezone
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from zipfile import ZipFile


def main(binary):
    tool = Path(__file__).resolve().parents[1] / "tools/prepare_osv.py"
    with tempfile.TemporaryDirectory() as tmp:
        archive = Path(tmp) / "export.zip"
        index = Path(tmp) / "index.json"
        args = [binary, "audit", "shop", "--vulnerabilities", index, "--json"]

        def audit(status):
            proc = subprocess.run(args, capture_output=True, timeout=15)
            if proc.returncode != status or proc.stderr:
                raise AssertionError(proc)
            return json.loads(proc.stdout)

        assert audit(1)["diagnostics"][0]["code"] == "E-AUDIT-002"
        version = next(c["version"] for c in json.loads(subprocess.check_output(
            [binary, "audit", "shop", "--json"]))["runtime"]["crates"] if c["name"] == "serde_json")
        # Keep the valid fixture away from the future boundary during clock adjustments.
        recent = (datetime.now(timezone.utc) - timedelta(hours=1)).isoformat()
        package = {"package": {"ecosystem": "crates.io", "name": "serde_json"},
                   "ranges": [{"type": "SEMVER", "events": [{"introduced": "0"}, {"fixed": version}]}]}
        with ZipFile(archive, "w") as output:
            for key in ["TEST-1", "TEST-2"]:
                record = {"id": key, "modified": recent, "affected": [package, package]}
                if key == "TEST-2":
                    record["withdrawn"] = recent
                output.writestr(key + ".json", json.dumps(record))
        subprocess.run([sys.executable, "-I", "-B", tool, archive, index], check=True, timeout=15)
        report = audit(0)
        scan = report["vulnerability_scan"]
        assert not scan["findings"] and scan["advisories"] == 1 and not report["verified"]
        assert scan["checked"] == len(report["runtime"]["crates"])
        assert scan["archive_sha256"] == sha256(archive.read_bytes()).hexdigest()
        assert scan["index_sha256"] == sha256(index.read_bytes()).hexdigest()
        data = json.loads(index.read_bytes())
        for row in data["records"]["TEST-1"]:
            row["ranges"][0]["events"].pop()
        index.write_text(json.dumps(data))
        proc = subprocess.run(args, capture_output=True, timeout=15)
        assert proc.returncode == 1 and not proc.stderr
        assert json.loads(proc.stdout)["vulnerability_scan"]["findings"] == [
            {"name": "serde_json", "version": version, "id": "TEST-1"}]
        for value in [dict(data, count=2), dict(data, latest_modified=1),
                      dict(data, latest_modified=data["latest_modified"] + 86400), {}]:
            index.write_text(json.dumps(value))
            assert audit(1)["diagnostics"][0]["code"] == "E-AUDIT-002"
        print(proc.stdout.decode().strip())


if __name__ == "__main__":
    main(sys.argv[1])
