# Compatibility

| Scope | Evidence |
|---|---|
| Windows x86_64 CLI host | Rust 1.90.0, MSVC, local build, lint, syntax and contract tests |
| Linux x86_64 CLI host | Ubuntu 24.04.5 LTS on WSL 2, Rust 1.90.0, GCC, clean local build, lint, syntax and contract tests |
| x86_64-unknown-linux-gnu | Experimental i32 subset via Rust 1.90.0 on Ubuntu WSL 2 |
| wasm32-wasip1 | Same subset with Node 18.19.1 WASI preview 1 |
| Other AION execution targets | Planned |

M4 E09 supports a development-only [loopback HTTP server](../adr/0010-http-lifecycle.md) on Linux x86_64 GNU. The Windows CLI scaffolds and checks the project. Server compilation and execution require a Linux host.

M3 E06 adds a locked CLI and core library on both experimental targets. [12 linked cart cases](../../examples/shared-cart/README.md) passed in four builds on Ubuntu. Windows ran the reference evaluator. No Windows artifact was generated.

M3 E08 ran the [resource cleanup host](../../tests/resources/host.rs) on Linux and WASI with optimization levels 0 and 2. Linux additionally verified file descriptor closure. Windows type-checked the generated module. This evidence covers a single module with a Rust host.

The [M0 hosted run](https://github.com/flavioguisantos/aion/actions/runs/50568646586) passed on Windows and Ubuntu at 935017d. M1 passed 18 tests including the 44-program conformance corpus and the schema suites on both local hosts. [M1 hosted run](https://github.com/flavioguisantos/aion/actions/runs/50569995122) at dc06aaa. See [local checks](../../CONTRIBUTING.md) and [record 8](../../AION/HISTORICO.md).

M2 passed 21 tests on both local hosts, including three IR tests. The [separate cart experiment](../../examples/shared-cart/README.md) ran inside Ubuntu only. No general target is certified. Checking source on Windows requires no Linux SDK. See the [target plan](../../AION/plano/17_TARGETS.md).
