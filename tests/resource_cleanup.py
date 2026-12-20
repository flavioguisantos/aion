"""Compile the reviewed host and AION resource module in isolated Linux CI."""
from pathlib import Path
import subprocess
import tempfile
import sys

from portability import run


def main(check_only):
    root = Path("tests/resources")
    cli = Path("target/debug/aion.exe" if sys.platform == "win32" else "target/debug/aion").resolve()
    emitted = run(cli, "probe", root / "cleanup.aion", "emit-resource")
    wasi = Path("tests/wasi.cjs").resolve()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "module.rs").write_bytes(emitted)
        (work / "host.rs").write_bytes((root / "host.rs").read_bytes())
        if check_only:
            run("rustc", "--edition=2024", "-Dwarnings", "--emit=metadata",
                work / "host.rs", "-o", work / "host.rmeta")
            print("Resource host type check passed")
            return
        for target in ("x86_64-unknown-linux-gnu", "wasm32-wasip1"):
            for opt in (0, 2):
                binary = work / f"cleanup-{target}-{opt}"
                run("rustc", "--edition=2024", "-Dwarnings", "--target", target, "-C",
                    f"opt-level={opt}", work / "host.rs", "-o", binary)
                cmd = ([binary] if target.startswith("x86") else
                       ["node", "--no-warnings", wasi, binary])
                result = subprocess.run(cmd, cwd=work, capture_output=True, timeout=20)
                if (result.returncode, result.stdout, result.stderr) != (0, b"cleanup-ok\n", b""):
                    raise AssertionError(result)
                print("Resource cleanup passed", target, opt, flush=True)


if __name__ == "__main__":
    check_only = sys.argv[1:] == ["--check"]
    if not check_only and (sys.platform != "linux" or len(sys.argv) != 1):
        raise SystemExit("Use the dedicated isolated Linux test environment")
    main(check_only)
