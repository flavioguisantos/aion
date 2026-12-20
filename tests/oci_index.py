"""Verify local index assembly from synthetic fixtures or tested native archives."""
import argparse
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile


PREFIX = "application/vnd.oci.image."
BLOBS = "blobs/sha256/"
CLI = Path("target/debug/aion" + (".exe" if os.name == "nt" else "")).resolve()


def tar(files):
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w", format=tarfile.USTAR_FORMAT) as archive:
        for name, data in files:
            member = tarfile.TarInfo(name)
            member.size = len(data)
            archive.addfile(member, io.BytesIO(data))
    return out.getvalue()


def fixture(arch, *, config_arch=None, machine=None, damage=None):
    files = {}

    def blob(kind, data):
        digest = sha256(data).hexdigest()
        files[BLOBS + digest] = data
        return dict(digest="sha256:" + digest, size=len(data), mediaType=PREFIX + kind)

    def path(descriptor):
        return BLOBS + descriptor["digest"][7:]

    def encode(doc):
        return json.dumps(doc).encode()

    machine = machine or {"amd64": 62, "arm64": 183}[arch]
    elf = b"\x7fELF\x02\x01\x01" + b"\0" * 11 + machine.to_bytes(2, "little")
    layer = blob("layer.v1.tar", tar([("server", elf)]))
    config = blob("config.v1+json", encode({
        "os": "linux", "architecture": config_arch or arch,
        "rootfs": {"type": "layers", "diff_ids": [layer["digest"]]},
    }))
    if damage == "layer size":
        layer["size"] += 1
    manifest = blob("manifest.v1+json", encode({
        "schemaVersion": 2, "mediaType": PREFIX + "manifest.v1+json",
        "config": config, "layers": [layer],
    }))
    manifest["platform"] = {"os": "linux", "architecture": arch}
    manifests = [manifest, manifest] if damage == "duplicate platform" else [manifest]
    files["index.json"] = encode({
        "schemaVersion": 2, "mediaType": PREFIX + "index.v1+json", "manifests": manifests,
    })
    files["oci-layout"] = encode({"imageLayoutVersion": "1.0.0"})
    files["manifest.json"] = encode([{"Config": path(config), "Layers": [path(layer)]}])
    if damage == "manifest digest":
        # A same-length change must fail even when the descriptor size still matches.
        files[path(manifest)] = files[path(manifest)].replace(b"schemaVersion", b"schemaVersioN")
    if damage == "config missing":
        del files[path(config)]
    items = list(files.items())
    if damage == "duplicate member":
        items.append(("index.json", files["index.json"]))
    if damage == "path traversal":
        items.append(("../escaped", b"unexpected"))
    return tar(items)


def invoke(amd, arm, output, error=None, *, reverse=False):
    inputs = ["--amd64", amd, "--arm64", arm]
    if reverse:
        inputs = ["--arm64", arm, "--amd64", amd]
    result = subprocess.run([CLI, "package", "oci-index", *inputs, "--output", output, "--json"],
                            capture_output=True, text=True, timeout=20)
    assert result.returncode == (0 if error is None else 1), result
    report = json.loads(result.stdout)
    if error:
        assert report["diagnostics"][0]["code"] == error, report
    return report


def inspect(output, report, sources):
    contents = {file.relative_to(output).as_posix(): file.read_bytes()
                for file in output.rglob("*") if file.is_file()}
    index = json.loads(contents.pop("index.json"))
    assert json.loads(contents.pop("oci-layout")) == {"imageLayoutVersion": "1.0.0"}
    assert index["schemaVersion"] == 2 and index["mediaType"] == PREFIX + "index.v1+json"
    assert report == {"schema_version": "1.0", "layout": str(output),
                      "index_sha256": sha256((output / "index.json").read_bytes()).hexdigest(),
                      "manifests": index["manifests"]}, report

    def take(descriptor):
        name = BLOBS + descriptor["digest"][7:]
        data = contents[name]
        assert descriptor["size"] == len(data)
        assert descriptor["digest"] == "sha256:" + sha256(data).hexdigest()
        referenced.add(name)
        return data

    referenced = set()
    for arch, source, descriptor in zip(("amd64", "arm64"), sources, index["manifests"], strict=True):
        assert descriptor["platform"] == {"os": "linux", "architecture": arch}
        manifest = json.loads(take(descriptor))
        config = json.loads(take(manifest["config"]))
        assert (config["os"], config["architecture"]) == ("linux", arch)
        layer, = manifest["layers"]
        take(layer)
        with tarfile.open(source, mode="r:") as archive:
            original, = json.load(archive.extractfile("index.json"))["manifests"]
            assert descriptor == {key: original[key] for key in descriptor}
            for item in (descriptor, manifest["config"], layer):
                assert take(item) == archive.extractfile(BLOBS + item["digest"][7:]).read()
    assert set(contents) == referenced, contents.keys()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--amd64", type=Path)
    parser.add_argument("--arm64", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if bool(args.amd64) != bool(args.arm64):
        parser.error("Supply both native archives or neither")

    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        amd = args.amd64 or work / "amd64.tar"
        arm = args.arm64 or work / "arm64.tar"
        if args.amd64 is None:
            amd.write_bytes(fixture("amd64"))
            arm.write_bytes(fixture("arm64"))
        input_hashes = [sha256(source.read_bytes()).hexdigest() for source in (amd, arm)]
        output = args.output or work / "first"
        repeat = work / "second"
        report = invoke(amd, arm, output)
        inspect(output, report, (amd, arm))
        repeated_report = invoke(amd, arm, repeat, reverse=True)
        inspect(repeat, repeated_report, (amd, arm))
        assert report["index_sha256"] == repeated_report["index_sha256"]
        assert (output / "index.json").read_bytes() == (repeat / "index.json").read_bytes()

        occupied = work / "existing"
        occupied.mkdir()
        invoke(amd, arm, occupied, "E-OCI-003")
        assert not list(occupied.iterdir())
        invoke(amd, arm, output, "E-OCI-003")
        inspect(output, report, (amd, arm))

        rejected = work / "rejected"
        invoke(arm, amd, rejected, "E-OCI-002")
        invoke(amd, amd, rejected, "E-OCI-002")
        bad = work / "bad.tar"
        for data in (
            fixture("arm64", config_arch="amd64"), fixture("arm64", machine=62),
            fixture("arm64")[:700],
            *(fixture("arm64", damage=damage) for damage in (
                "layer size", "manifest digest", "config missing", "duplicate platform",
                "duplicate member", "path traversal",
            )),
        ):
            bad.write_bytes(data)
            invoke(amd, bad, rejected, "E-OCI-002")
            assert not rejected.exists()
        assert not list(work.glob(".aion-oci-index-*"))
        assert [sha256(source.read_bytes()).hexdigest() for source in (amd, arm)] == input_hashes
        print("OCI index platform selection, digest checks, reproducibility and rejection cases passed.")


if __name__ == "__main__":
    main()
