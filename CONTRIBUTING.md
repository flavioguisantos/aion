# Contributing

Keep source and technical documentation in English. Use an isolated environment. Include positive and negative fixtures for changes to grammar or diagnostics. Explain semantics and alternatives in an ADR. Review dependency provenance, licenses and lockfile changes. Keep publishing disabled until authorized.

The [workflow](.github/workflows/ci.yml) and local runs use the [same checks](tests/ci.ps1) for Rust version, formatting, locked build, Clippy, tests and schema contracts.

```sh
pwsh -NoProfile -File tests/ci.ps1
```

Run from the root with PowerShell 7.5+ and Python 3.11+ for the schema suite. Supply `-Python /path/to/python` if needed. Test-Json validates JSON Schema and Python's tomllib reads the generated TOML. For offline builds populate the Cargo cache first. A green local run does not certify other platforms.

## Optional Windows and WSL matrix

With the local Rust tools on PATH and a prepared WSL distribution, run both from PowerShell 7 at the repository root:

```powershell
pwsh -NoProfile -File tests/ci.ps1 && wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py
```

The WSL helper expects a non-root user, Python 3.11+, PowerShell 7.5+, GCC, the pinned Rust distribution at `~/rust-1.90.0` and a populated Cargo cache. It copies build inputs to a fresh Linux directory, runs Cargo offline and removes the temporary copy. It does not install a distribution. WSL mounts can still expose host files. Only run trusted project inputs.

**Local storage:** If the WSL disk is registered under `.local-tools/wsl-aion`, preserve that directory when cleaning or moving the checkout. Git ignores it.

## Frontend conformance

Add complete modules to `tests/compile-pass/m1` or `tests/compile-fail/m1`. A negative fixture starts with a comment containing its single expected code. The Rust suite reads each twice, checks deterministic output and exercises bounded mutations. To replay one parser input in an isolated workspace, pipe bytes to `cargo run --locked -p aion-syntax --example fuzz_stdin`. This entry point accepts up to 1 MiB. Ordinary diagnostics are expected. Panics and hangs need investigation.
