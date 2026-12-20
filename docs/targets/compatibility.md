# Compatibility

| Scope | Evidence |
|---|---|
| Windows x86_64 CLI host | Rust 1.90.0, MSVC, local build, lint, syntax and contract tests |
| Linux x86_64 CLI host | Ubuntu 24.04.5 LTS on WSL 2, Rust 1.90.0, GCC, clean local build, lint, syntax and contract tests |
| All AION execution targets | Planned. No executable backend exists |

On 2026-12-19 both local hosts passed the same 11 Rust tests and all three schema suites. The hosted GitHub Actions matrix has not run. See [local checks](../../CONTRIBUTING.md) and [record 7](../../AION/HISTORICO.md).

The generated manifest identifies a future Linux target. Checking its source on Windows requires no Linux SDK. See the [target plan](../../AION/plano/17_TARGETS.md).
