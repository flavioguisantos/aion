# ADR-0003 — Memory

Status — Proposed

## Direction

Limit initial executable values to copyable scalars. Specify moves, shared reads and exclusive writes before adding non-copy resources.

## Alternatives and verification

Reference counting or tracing could simplify some APIs but change resource lifetime and runtime costs. Require use-after-move and deterministic cleanup tests before M3 acceptance.
