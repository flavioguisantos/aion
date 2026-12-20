"""Convert the public crates.io OSV export into a local AION advisory index."""
from datetime import datetime
from hashlib import sha256
import io
import json
from pathlib import Path
import re
import sys
from zipfile import ZipFile


def require(ok):
    if not ok:
        raise ValueError("Invalid or unsupported crates.io OSV export")


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs))
    return result


def prepare(data):
    records = {}
    latest = 0
    with ZipFile(io.BytesIO(data)) as archive:
        members = archive.infolist()
        require(0 < len(members) <= 50000 and sum(m.file_size for m in members) <= 128 << 20)
        seen = set()
        for member in members:
            require(member.file_size <= 2 << 20)
            doc = json.loads(archive.read(member), object_pairs_hook=unique)
            key = doc["id"]
            require(re.fullmatch(r"[A-Za-z0-9._-]{1,128}", key)
                    and member.filename == key + ".json" and key not in seen)
            seen.add(key)
            modified = datetime.fromisoformat(doc["modified"])
            require(modified.tzinfo is not None)
            latest = max(latest, int(modified.timestamp()))
            if doc.get("withdrawn"):
                continue
            require(isinstance(doc["affected"], list) and doc["affected"])
            rows = []
            for item in doc["affected"]:
                package = item["package"]
                if package["ecosystem"] != "crates.io":
                    continue
                require(isinstance(package["name"], str) and package["name"])
                rows.append({"name": package["name"], "ranges": item.get("ranges", []),
                             "versions": item.get("versions", [])})
            if rows:
                records[key] = rows
    require(records)
    return {"format": "osv-crates-1", "archive_sha256": sha256(data).hexdigest(),
            "latest_modified": latest, "count": len(records), "records": records}


def main(source, destination):
    with Path(source).open("rb") as stream:
        data = stream.read((32 << 20) + 1)
    require(len(data) <= 32 << 20)
    payload = json.dumps(prepare(data), sort_keys=True, separators=(",", ":"))
    require(len(payload) <= 16 << 20)
    with Path(destination).open("x", encoding="utf-8") as output:
        output.write(payload)


if __name__ == "__main__":
    main(*sys.argv[1:])
