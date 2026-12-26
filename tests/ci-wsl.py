"""Run CI on the Linux filesystem without sharing Windows build artifacts."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--m2", action="store_true", help="Run the trusted cart on ELF and WASI")
    parser.add_argument("--m3", action="store_true", help="Run M2 and the linked cart on ELF and WASI")
    parser.add_argument("--m4", action="store_true", help="Run M2/M3 and local Linux HTTP checks")
    parser.add_argument("--m5", action="store_true", help="Run the manual workflow service demonstration")
    opts = parser.parse_args()
    if os.geteuid() == 0:
        raise SystemExit("Run Linux CI as an unprivileged user.")
    root = Path(__file__).resolve().parents[1]
    with (root / "rust-toolchain.toml").open("rb") as manifest:
        channel = tomllib.load(manifest)["toolchain"]["channel"]
    tools = Path.home() / f"rust-{channel}"
    env = dict(os.environ, PATH=f"{tools}/bin:/usr/bin:/bin", CARGO_NET_OFFLINE="true")
    env.pop("CARGO_TARGET_DIR", None)
    with tempfile.TemporaryDirectory(prefix="aion-ci-", dir="/tmp") as tmp:
        for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
            shutil.copyfile(root / name, Path(tmp) / name)
        for name in ("crates", "templates", "tests", "schemas", "tools"):
            shutil.copytree(root / name, Path(tmp) / name, symlinks=True, ignore=shutil.ignore_patterns("target","__pycache__"))
        shutil.copytree(root / "examples/shared-cart", Path(tmp) / "examples/shared-cart")
        shutil.copytree(root / "docs/language", Path(tmp) / "docs/language")
        subprocess.run(
            ["pwsh", "-NoProfile", "-File", "tests/ci.ps1"],
            cwd=tmp, env=env, check=True,
        )
        if opts.m2 or opts.m3 or opts.m4:
            subprocess.run(["python3", "tests/portability.py"], cwd=tmp, env=env, check=True)
        if opts.m3 or opts.m4:
            subprocess.run(["python3", "tests/resource_cleanup.py"], cwd=tmp, env=env, check=True)
            subprocess.run(["python3", "tests/linked_cart.py"], cwd=tmp, env=env, check=True)
            subprocess.run(["python3", "tests/release_gate.py"], cwd=tmp, env=env, check=True)
        if opts.m4:
            for args in [["fmt","--all","--","--check"], ["clippy","--locked","--all-targets","--","-D","warnings"], ["test","--locked"]]:
                subprocess.run(["cargo", *args], cwd=Path(tmp) / "crates/aion-server", env=env, check=True)
            subprocess.run(["python3", "tests/server_http.py", "--evidence", "evidence"], cwd=tmp, env=env, check=True)
            subprocess.run(["python3", "tests/oci.py"], cwd=tmp, env=env, check=True)
            subprocess.run(["python3", "tests/kubernetes.py"], cwd=tmp, env=env, check=True)
        if opts.m5:
            subprocess.run(["python3", "-B", "tests/workflow_service.py", "target/debug/aion"],
                           cwd=tmp, env=env, check=True)


if __name__ == "__main__":
    main()
