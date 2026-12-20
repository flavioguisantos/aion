# ADR-0031 — Offline server audit

Status — E12 experimental, Linux x86_64 development projects

This document covers the default 1.0 audit. [ADR-0033](0033-server-advisories.md) adds optional local advisory matching in report 1.1.

## Command

Run `aion audit [DIR] --dependencies --capabilities --json` after reviewing and locking a server or cart-server project. DIR defaults to the current directory. Both checks always run, including when flags are omitted. The command only reads project inputs. It never starts Cargo or the server, contacts a registry, opens receipts or rewrites the lock.

Success returns exit 0 and a [versioned report](../../schemas/server-audit.schema.json). Without --json the CLI writes a summary to stderr. Failures use the existing semantic diagnostic envelope with exit 1 for project or review rejection, 2 for usage and 3 for inaccessible inputs.

## Evidence and policy

- Resolve and type-check the complete local graph. Require the exact normalized project lock, even for a single package. Include source and manifest digests, target lists and dependency edges.
- Reuse the same parsed server configuration as code generation. Report loopback binding, optional worker storage, cart handling, probe paths, connection bound and shutdown grace period. Invalid declarations fail before a successful report can be emitted.
- Compare the embedded runtime Cargo manifest and lock against [review.json](../../crates/aion-server/review.json) using SHA-256 over UTF-8 with LF endings. Require crates.io provenance, lock checksums and a declared license for each external crate. Include all locked platforms, even dependencies unused on Linux. Fail on missing, duplicate or extra license entries by package name. The current baseline supports a single version per crate name.
- Apply the runtime check during development builds as well. A mismatch raises E-AUDIT-001. After a dependency change, inspect the lock diff, origins, checksums and license expressions via `cargo metadata --locked --format-version 1 --manifest-path crates/aion-server/Cargo.toml`. Review changes before updating the two digests and license map together. The [Linux integration test](../../tests/server_http.py) compares the map with Cargo metadata and binds audit and build to the same project lock hash.

## Limits

The trusted input is the compiled CLI and its reviewed baseline. Checksums describe locked archives. This command does not inspect installed files or verify a binary. License strings are declarations from Cargo metadata. Local AION package licenses, license compatibility, live advisory matching, signatures, SBOM and target certification remain outside this check. Reports always set `vulnerability_scan` to `not_run` and `verified` to false. A passing audit alone cannot authorize release.
