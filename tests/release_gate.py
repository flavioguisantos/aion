"""Check local scalar candidates in the isolated Linux CI workspace."""
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from portability import run


def check(condition, message):
    if not condition:
        raise AssertionError(message)


def main():
    cli = Path("target/debug/aion").resolve()
    cart = Path("examples/shared-cart")
    vectors = json.loads((cart / "release-tests.json").read_text())
    for target in ["linux-x86_64", "wasm32-wasip1"]:
        args = ["--profile", "release", "--target", target, "--json"]
        report = json.loads(run(cli, "build", cart, *args))
        bundle = cart / report["directory"]
        artifact = bundle / report["artifact"]
        stored = bundle / "report.json"
        check(json.loads(stored.read_text()) == report, "Unexpected candidate report")
        run("pwsh", "-NoProfile", "-File", "tests/conformance/release.ps1", stored)
        digest = sha256(artifact.read_bytes()).hexdigest()
        check(report["target"] == target and report["tests_per_build"] == len(vectors), report)
        check(report["builds"] == [digest, digest] and report["artifact_sha256"] == digest, report)
        for key, file in [("tests_sha256", "release-tests.json"), ("lock_sha256", "aion.lock")]:
            check(report[key] == sha256((cart / file).read_text().encode()).hexdigest(), key)
        check(not any(bundle.parent.glob(".stage-*")), "Unclean staging area")
        command = ([artifact] if target == "linux-x86_64" else
                   ["node", "--no-warnings", "tests/wasi.cjs", artifact])
        for quantity, cents, expected in vectors:
            check(run(*command, str(quantity), str(cents)) == (expected + "\n").encode(), expected)
        print("Release gate passed", target, digest, report["runtime"], flush=True)

        with tempfile.TemporaryDirectory() as tmp:
            broken = Path(tmp) / "cart"
            shutil.copytree(cart, broken, ignore=shutil.ignore_patterns("out"))
            tools = Path(tmp) / "tools"
            tools.mkdir()
            (tools / "timeout").symlink_to(shutil.which("timeout"))
            missing = subprocess.run([cli, "build", broken, *args], capture_output=True,
                                     env=dict(os.environ, PATH=str(tools)), timeout=30)
            check(missing.returncode == 1 and
                  json.loads(missing.stdout)["diagnostics"][0]["code"] == "E-BUILD-001", missing)
            check(not list((broken / "out/cli" / target / "release").iterdir()),
                  "Missing compiler left staged files")
            print("Missing tool blocked", target, flush=True)
        with tempfile.TemporaryDirectory() as tmp:
            broken = Path(tmp) / "cart"
            shutil.copytree(cart, broken, ignore=shutil.ignore_patterns("out"))
            suite = broken / "release-tests.json"
            tests = json.loads(suite.read_text())
            tests[-1][-1] = "wrong"
            suite.write_text(json.dumps(tests))
            run(cli, "lock", broken)
            failed = subprocess.run([cli, "build", broken, *args], capture_output=True, timeout=30)
            check(failed.returncode == 1 and
                  json.loads(failed.stdout)["diagnostics"][0]["code"] == "E-TEST-001", failed)
            check(not (broken / "out").exists(), "Failed test left a candidate")
            print("Failed suite blocked", target, flush=True)


if __name__ == "__main__":
    if sys.platform != "linux":
        raise SystemExit("Use the dedicated isolated Linux test environment")
    main()
