# ADR-0003 — Memory

Status — Accepted for M3 static checking only

## Direction

Use affine ownership for opaque Resource values. A move invalidates the previous binding. Unused owners are legal. Restrict loans to calls so the checker needs no inferred lifetimes or heap tracking. Shared readers coexist and an exclusive writer excludes every other access. See the [rules](../language/spec.md) and [tests](../../crates/aion-syntax/tests/m3.rs).

Execution remains scalar only. Before executing resources, implement exactly one cleanup per remaining owner at scope exit or replacement, including early returns and errors. A moved binding must never clean up the transferred value.

## Alternatives and verification

Reference counting or tracing could simplify some APIs but change resource lifetime and runtime costs. Require use-after-move and deterministic cleanup tests before M3 acceptance.
