"""Run only the reviewed locked project inside the dedicated Linux test environment."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from portability import run


def main():
    cart = Path("examples/shared-cart")
    cases = json.loads((cart / "release-tests.json").read_text())
    required = {"375", "0", "E-DOMAIN-NEGATIVE_QUANTITY", "E-DOMAIN-INVALID_PRICE", "E-OVERFLOW"}
    if not required.issubset({v for _, _, v in cases}):
        raise ValueError("Missing mandatory linked cart cases")
    run("cargo", "build", "--offline", "--locked", "-p", "aion-cli")
    cli = Path("target/debug/aion").resolve()
    run(cli, "check", cart, "--locked", "--json")
    for target, triple, magic in [
        ("linux-x86_64", "x86_64-unknown-linux-gnu", b"\x7fELF"),
        ("wasm32-wasip1", "wasm32-wasip1", b"\0asm"),
    ]:
        probe = [cli, "probe", cart, "--target", target]
        emitted = run(*probe, "emit")
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp) / "linked.rs"
            source.write_bytes(emitted)
            for opt in (0, 2):
                dest = Path(tmp) / f"linked-{opt}"
                run("rustc", "--edition=2024", "--target", triple, "-C", f"opt-level={opt}",
                    source, "-o", dest)
                artifact = dest.read_bytes()
                if not artifact.startswith(magic):
                    raise ValueError(f"Wrong format for {target}")
                cmd = ([dest] if target == "linux-x86_64" else
                       ["node", "--no-warnings", "tests/wasi.cjs", dest])
                for quantity, cents, expected in cases:
                    args = [str(quantity), str(cents)]
                    reference = run(*probe, "eval", *args)
                    if reference != (expected + "\n").encode() or run(*cmd, *args) != reference:
                        raise AssertionError((target, opt, args, expected))
                for args in [[], ["💶", "10"], ["2147483648", "1"], ["1", "2", "3"]]:
                    bad = subprocess.run([*cmd, *args], capture_output=True, timeout=10)
                    if (bad.returncode, bad.stdout, bad.stderr) != (2, b"", b"E-ARGUMENTS\n"):
                        raise AssertionError((target, args, bad))
                print("M3", target, opt, len(cases), "passed", sha256(artifact).hexdigest())


if __name__ == "__main__":
    if sys.platform != "linux":
        raise SystemExit("Use an isolated Linux environment")
    main()
