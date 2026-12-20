"""Verify local OCI archives on isolated GNU/Linux. Docker mode is for ephemeral CI only."""
import argparse
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import tarfile
import tempfile
import time

from server_http import ARCH, MACHINE, TARGET, check, cli, event, request, running


def digest(data):
    return sha256(data).hexdigest()


def inspect_image(image, report):
    check(digest(image) == report["archive_sha256"], "Archive hash mismatch")
    with tarfile.open(fileobj=io.BytesIO(image), mode="r:") as archive:
        paths = {"index.json", "oci-layout", "manifest.json", "blobs", "blobs/sha256"}
        paths.update("blobs/sha256/" + report[key][7:]
                     for key in ("manifest_digest", "config_digest", "layer_digest"))
        check(set(archive.getnames()) == paths and len(archive.getnames()) == len(paths), "Extra files")
        check(all(m.mtime == m.uid == m.gid == 0 and (m.isfile() or m.isdir())
                  for m in archive), "Noncanonical archive")
        read = lambda name: archive.extractfile(name).read()
        check(json.loads(read("oci-layout")) == {"imageLayoutVersion": "1.0.0"}, "Layout")

        def blob(descriptor, key, media):
            expected = report[key + "_digest"]
            payload = read("blobs/sha256/" + expected[7:])
            check(descriptor["digest"] == expected == "sha256:" + digest(payload)
                  and descriptor["size"] == len(payload)
                  and descriptor["mediaType"] == "application/vnd.oci.image." + media, key)
            return payload

        index = json.loads(read("index.json"))
        descriptor, = index["manifests"]
        check(index["schemaVersion"] == 2 and descriptor["platform"] ==
              {"os": "linux", "architecture": ARCH}, index)
        manifest = json.loads(blob(descriptor, "manifest", "manifest.v1+json"))
        check(manifest["schemaVersion"] == 2, manifest)
        layer, = manifest["layers"]
        config = json.loads(blob(manifest["config"], "config", "config.v1+json"))
        check(config["architecture"] == ARCH and config["os"] == "linux", config)
        check(config["rootfs"] == {"type": "layers", "diff_ids": [layer["digest"]]}, config)
        settings = config["config"]
        check(settings["User"] == "65532:65532" and settings["Entrypoint"] == ["/server"]
              and settings["StopSignal"] == "SIGTERM", settings)
        for key in ("lock", "sbom"):
            check(settings["Labels"]["org.aion." + key + ".sha256"] == report[key + "_sha256"], key)
        data = blob(layer, "layer", "layer.v1.tar")
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as filesystem:
            member, = filesystem.getmembers()
            check(member.name == "server" and member.isfile() and member.mode == 0o555
                  and member.uid == member.gid == member.mtime == 0, member)
            binary = filesystem.extractfile(member).read()
            check(digest(binary) == report["artifact_sha256"], "Binary hash mismatch")
            check(int.from_bytes(binary[18:20], "little") == MACHINE, "Wrong ELF machine")
            return binary


def docker(*args):
    return subprocess.check_output(["docker", *args], text=True, timeout=60).strip()


def container_test(path, report):
    check(os.environ.get("GITHUB_ACTIONS") == "true", "Use an isolated hosted runner")
    docker("load", "--input", path)
    image = report["config_digest"]
    check(docker("image", "inspect", "--format", "{{.Architecture}}", image) == ARCH, image)
    cid = docker("create", "--pull=never", "--network=host", "--read-only", "--cap-drop=ALL",
                 "--security-opt=no-new-privileges", "--pids-limit=64", "--memory=128m", image)
    try:
        docker("start", cid)
        for _ in range(50):
            lines = docker("logs", cid).splitlines()
            if lines:
                break
            time.sleep(0.1)
        listening = json.loads(lines[0])
        host, port = listening["address"].split(":")
        check(listening["event"] == "listening" and host == "127.0.0.1", listening)
        check(docker("inspect", "--format", "{{.Config.User}}", cid) == "65532:65532", cid)
        request((host, int(port)), "/healthz", 200)
        docker("stop", "--time=6", cid)
        check(docker("inspect", "--format", "{{.State.ExitCode}}", cid) == "0", cid)
        check([json.loads(line)["event"] for line in docker("logs", cid).splitlines()]
              == ["listening", "draining", "stopped"], "Docker lifecycle")
        print("Docker non-root HTTP and SIGTERM passed", flush=True)
    finally:
        docker("rm", "--force", cid)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--docker", action="store_true")
    parser.add_argument("--evidence", type=Path, help="Save the verified native archive")
    args = parser.parse_args()
    check(os.geteuid() != 0, "Non-root host required")
    with tempfile.TemporaryDirectory() as tmp:
        project = Path(tmp) / "hello-api"
        subprocess.run([Path("target/debug/aion").resolve(), "new", project.name, "--template", "server", "--target", TARGET],
                       cwd=tmp, check=True, timeout=10)
        manifest = project / "aion.toml"
        manifest.write_text(manifest.read_text().replace("127.0.0.1:8080", "127.0.0.1:0"))
        cli("lock", project)
        cli("audit", project, "--json")
        command = ("package", "oci", project, "--product", "server", "--arch", ARCH, "--json")
        report = json.loads(cli(*command))
        check(report["target"] == TARGET, report)
        path = project / report["archive"]
        subprocess.run(["pwsh", "-NoProfile", "-File", "tests/conformance/release.ps1",
                        path.with_name("report.json"), "server-oci"], check=True, timeout=30)
        check(json.loads(path.with_name("report.json").read_bytes()) == report, report)
        check(digest((project / "aion.lock").read_bytes()) == report["lock_sha256"], report)
        check(digest(path.with_name("sbom.cdx.json").read_bytes()) == report["sbom_sha256"], report)
        image = path.read_bytes()
        server = project / "extracted"
        server.write_bytes(inspect_image(image, report))
        server.chmod(0o555)
        denied = subprocess.run([server, "--pod"], env={"AION_POD_IP": "10.244.0.2"},
                                capture_output=True, timeout=3)
        check(denied.returncode == 1 and json.loads(denied.stderr)
              == {"event": "server_error", "kind": "InvalidInput"}, denied)
        with running(server) as (proc, address):
            request(address, "/healthz", 200)
            proc.send_signal(signal.SIGTERM)
            event(proc, "draining")
        second = json.loads(cli(*command))
        check(second["archive"] != report["archive"] and image == (project / second["archive"]).read_bytes(),
              "Non-reproducible archive")
        print("OCI layout, single static executable, HTTP and two identical builds passed", flush=True)
        if args.docker:
            container_test(path, report)
        if args.evidence is not None:
            args.evidence.mkdir(parents=True, exist_ok=True)
            (args.evidence / "image.tar").write_bytes(image)


if __name__ == "__main__":
    main()
