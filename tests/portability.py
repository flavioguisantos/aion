"""Compare one trusted pure AION module across the interpreter, ELF and WASI."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def run(*args, source=None):
    return subprocess.run(
        args, input=source, check=True, timeout=60, stdout=subprocess.PIPE
    ).stdout


def main():
    root = Path("examples/shared-cart")
    source = (root / "total.aion").read_bytes()
    vectors = json.loads((root / "vectors.json").read_text())
    if [3, 125, "375"] not in vectors or not any(v[2] == "E-OVERFLOW" for v in vectors):
        raise ValueError("The common cart and overflow vectors are mandatory")
    run("cargo", "build", "--locked", "-p", "aion-ir", "--example", "probe")
    probe = Path("target/debug/examples/probe").resolve()
    emitted = run(probe, "emit", source=source)
    print("Source SHA-256", sha256(source).hexdigest())
    print("Rust backend SHA-256", sha256(emitted).hexdigest())
    print(run("rustc", "--version").decode().strip(), "Node", run("node", "-v").decode().strip())
    with tempfile.TemporaryDirectory() as out:
        src = Path(out) / "cart.rs"
        src.write_bytes(emitted)
        targets = {}
        for target, magic in [("x86_64-unknown-linux-gnu", b"\x7fELF"), ("wasm32-wasip1", b"\0asm")]:
            for opt in (0, 2):
                dest = Path(out) / f"cart-{target}-{opt}"
                run("rustc", "--edition=2024", "--target", target, "-C", f"opt-level={opt}",
                    src, "-o", dest)
                artifact = dest.read_bytes()
                if not artifact.startswith(magic):
                    raise ValueError(f"Wrong format for {target}")
                print(dest.name, sha256(artifact).hexdigest())
                targets[dest.name] = (["node", "--no-warnings", "tests/wasi.cjs", dest]
                                      if target.startswith("wasm") else [dest])
        for quantity, cents, expected in vectors:
            args = [str(quantity), str(cents)]
            outputs = {"reference": run(probe, "eval", *args, source=source)}
            for name, command in targets.items():
                outputs[name] = run(*command, *args)
            if any(value != (expected + "\n").encode() for value in outputs.values()):
                raise AssertionError((args, expected, outputs))
            print(f"{quantity} * {cents} => {expected} (reference + 4 builds)")


if __name__ == "__main__":
    if sys.platform != "linux":
        raise SystemExit("Use an isolated x86_64 Linux test environment")
    main()
