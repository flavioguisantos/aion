# ADR-0001 — Rust workspace

Status — Applied for prototype

## Direction

Separate the filesystem and process interface from a reusable Rust library. Pin 1.90.0, commit Cargo.lock and forbid unsafe workspace code.

## Alternatives and verification

A single binary would simplify setup but couple analysis tests to process I/O. The library has no third-party dependencies. Review toolchain updates with both CI hosts.
