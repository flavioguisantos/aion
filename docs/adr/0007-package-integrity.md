# ADR-0007 — Package integrity

Status — Proposed

## Direction

Resolve local packages first. Record origins, versions, checksums and target conditions in a frozen lockfile. Require explicit review before new dependencies or build scripts.

## Alternatives and verification

A remote registry adds trust and availability concerns. M3 must reject altered inputs and reproduce builds in clean directories. Cargo.lock currently covers Rust only.
