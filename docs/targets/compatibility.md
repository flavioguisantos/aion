# Compatibility

| Scope | Evidence |
|---|---|
| Windows x86_64 CLI host | Rust 1.90.0, MSVC, local build, lint, syntax and contract tests |
| Linux x86_64 CLI host | Ubuntu 24.04.5 LTS on WSL 2, Rust 1.90.0, GCC, clean local build, lint, syntax and contract tests |
| Other AION execution targets | Planned |

The [M0 hosted run](https://github.com/flavioguisantos/aion/actions/runs/50568646586) passed on Windows and Ubuntu at 935017d. M1 passed 18 tests including the 44-program conformance corpus and the schema suites on both local hosts. M1 has not been pushed. See [local checks](../../CONTRIBUTING.md) and [record 8](../../AION/HISTORICO.md).
