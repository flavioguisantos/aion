# Shared cart · M3 linked project and M4 HTTP example

Generate the [HTTP example](../../docs/adr/0024-cart-contract.md) with `aion new shop --template cart-server`. The generator combines the [server files](server/) and the same pricing package used below. Run the build in the generated project. The [HTTP vectors](server/vectors.json) are independent of the CLI release suite.

The [entry point](src/main.aion) imports [pricing](packages/pricing/src/lib.aion) from a local core library. The [manifest](aion.toml) selects both targets. The [lock](aion.lock) pins the normalized sources. A zero quantity or price is valid. A negative quantity takes precedence over a negative price. A product above 2147483647 cents reports E-OVERFLOW.

Run the following in the prepared environment to check both M2 and M3.

```powershell
wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m3
```

On 2026-12-20, the [isolated harness](../../tests/linked_cart.py) matched [12 vectors](release-tests.json) against the interpreter for each build. Four invalid argument lists per build returned status 2, including Unicode input and out-of-range i32. The following SHA-256 values identify that run.

| Target | Optimization | SHA-256 |
|---|---|---|
| linux-x86_64 | 0 | e7d2269574d0d21736c592ac57d96bf0388335b620487b41690ba2e8bf2a4b94 |
| linux-x86_64 | 2 | b51e178be72948cb0b0d6d1bd2f621364d6788fb43283936ba086dc6c1e23ecd |
| wasm32-wasip1 | 0 | 5a9d8e602cd6c2c53cd0d99bb57296cb77965ea46f7809462b10585524471157 |
| wasm32-wasip1 | 2 | cdfa12461db059c8fed6752b5e59aae794742369920fab36f87ebf000bd2f6f8 |

See [ADR-0023](../../docs/adr/0023-library-profiles.md) for linker limits. The optimization level 0 probe hashes vary between temporary directories.

## E07 local release candidates

In the prepared isolated Linux environment with aion on PATH, run from the repository root.

```sh
aion test examples/shared-cart --target linux-x86_64 --json
aion build examples/shared-cart --profile release --target linux-x86_64 --json
aion build examples/shared-cart --profile release --target wasm32-wasip1 --json
```

The [gate](../../docs/adr/0021-release-gate.md) uses relative source names, optimization level 2 and fixed compilation flags. Two independent WSL CI runs each produced two identical unsigned binaries per target on 2026-12-20. The harness checked the reports, reran the 12 cases on each final candidate and rejected a failing test and missing compiler. CI removed its temporary outputs.

| Target | Candidate SHA-256 |
|---|---|
| linux-x86_64 | 914c44361140b6d39dbcdd2b8fae71363ed59aa20615669c6aabf12d2c634809 |
| wasm32-wasip1 | 78fbc7dbc274278dcf850100ce8bf1e6ad497ff36aaacc02cd1f52f0216e458e |

# M2 baseline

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
