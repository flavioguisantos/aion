# Shared cart · M2 experiment

The same [AION source](total.aion) is lowered once for code generation. The experiment emits Rust from validated IR and compiles the result with rustc for Linux ELF and WASI preview 1. The interpreter independently evaluates the IR from the same source. All three paths are compared with the [expected outputs](vectors.json). This is a portability test, not a shopping API.

## Reproduce in the prepared WSL environment

From the Windows project root, using the dedicated unprivileged test account:

```powershell
wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m2
```

This runs [local CI](../../CONTRIBUTING.md) and the [differential harness](../../tests/portability.py) in a temporary directory. On an equivalent isolated x86_64 Linux host run `python3 tests/portability.py` with the locked dependencies cached, Rust 1.90.0, the wasm32-wasip1 standard library, a native linker and Node with WASI preview 1. Only use trusted fixtures. The hosted workflow runs IR unit tests but does not execute generated binaries.

## Boundary

One public function, i32 parameters and result, immutable local bindings, integer literals and checked addition, subtraction and multiplication. The IR allows up to 256 instructions. Inputs are decimal i32 process arguments. Output is a decimal result or the token E-OVERFLOW on stdout. Malformed arguments exit with status 2. A negative quantity is currently just an integer. Domain validation belongs to M3.

Calls, branches, mutable locals, booleans and multiple functions are accepted by the broader frontend but excluded from this backend. No unrestricted AION build or run command is enabled. WASI execution does not imply browser support.

## Observed on 2026-12-19

Ubuntu 24.04.5 WSL 2, Rust 1.90.0, Node 18.19.1. Each row matched the reference in all four builds. Generated artifacts were temporary. Hashes identify this run and are not reproducibility guarantees.

| Quantity | Unit cents | Output |
|---:|---:|---:|
| 3 | 125 | 375 |
| 0 | 125 | 0 |
| 1 | 2147483647 | 2147483647 |
| 2 | 2147483647 | E-OVERFLOW |
| -2147483648 | -1 | E-OVERFLOW |

| Input or output | SHA-256 |
|---|---|
| AION source | `5f20a89014eddbe76d000053c76c383bc1f9e82c1c79e8de003dde912f6f3d0d` |
| Emitted Rust | `91b0fa627780a4a4d6274bd22c953d9de292fc238b34000e640cff175fab05c7` |
| Linux opt-level 0 | `b9ec2ba2f2443cde57d86c40862e147a9d1d4fa0af656ffdb9bc08e1ba649837` |
| Linux opt-level 2 | `d586403068643f295020c344d91863d57a24304473a136daf2bfa4ac1b4a3ccd` |
| WASI opt-level 0 | `6063cbf47e2852cf57d1a2e3b903c39caa904437d57a2a6e0accd57875be5b69` |
| WASI opt-level 2 | `7b9fd7b3090cc3a187f513e2004855f20eafcd303bc2ca1098a37131f897eb5c` |
