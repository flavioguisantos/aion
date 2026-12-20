# ADR-0021 — Experimental release candidates

## Scope

Use one declared target per invocation for the [bounded scalar backend](0023-library-profiles.md). Run only reviewed projects in a private, isolated Linux x86_64 workspace. Supply an absolute trusted PATH with GNU timeout, a standalone Rust 1.90.0 toolchain, GCC, GNU ld and ldd for Linux, or wasm32-wasip1 support and Node with WASI preview 1 for WASI. The CLI runs generated code and does not provide isolation. Use the [WSL test command](../../examples/shared-cart/README.md) for the reference cart.

## Decision

1. Require the exact lock, including the normalized SHA-256 of release-tests.json. Use UTF-8 JSON with 1 to 256 cases and a 64 KiB limit. Each row lists i32 arguments followed by a string containing the exact expected decimal result or error token. Evaluate every row against the reference IR. A missing, invalid or failing suite stops the build.
2. Resolve the project and emit Rust independently for each build. Use two new directories, a relative source path, fixed crate name, edition 2024, optimization level 2 and no debug info. Set SOURCE_DATE_EPOCH to zero. Limit individual child processes to 30 seconds with a two-second kill grace period.
3. Check binary magic, exit status and exact stdout for every case on each artifact. Run native ELF directly or use the Node WASI adapter with no preopened directories. Check SHA-256 before and after execution, compare the two digests and recheck the staged candidate and locked inputs.
4. On success, rename a directory containing the exact tested binary and its [report](../../schemas/release-report.schema.json) into a unique output directory. Never reuse an old success for a failed run. Failures return nonzero. A hard interruption can leave a hidden staging directory, which is never a candidate.

The lock digest identifies the input revision independent of Git. Compare the artifact digest with both builds and recompute the normalized hashes of the lock and suite. The [integration test](../../tests/release_gate.py) also checks the persisted report against stdout and reruns the final binary. Reports and directory names include run-specific metadata. Byte equality covers the unsigned executable with the same host and tools.

## Limits

A passing reference suite alone cannot check backend behavior. A single compilation cannot establish repeatability. The extra build and executions increase latency, so the gate is explicit. Reports are unauthenticated and always set verified and signed to false. Cross-host reproducibility, audit, SBOM, signatures, certification and publication require further work. No skip-tests option is available.
