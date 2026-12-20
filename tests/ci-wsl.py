"""Run CI on the Linux filesystem without sharing Windows build artifacts."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib


def main():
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
        for name in ("crates", "templates", "tests", "schemas"):
            shutil.copytree(root / name, Path(tmp) / name, symlinks=True)
        subprocess.run(
            ["pwsh", "-NoProfile", "-File", "tests/ci.ps1"],
            cwd=tmp, env=env, check=True,
        )


if __name__ == "__main__":
    main()
