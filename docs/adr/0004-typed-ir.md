# ADR-0004 — Typed IR

Status — Proposed

## Direction

Lower resolved types to a target-neutral IR with explicit operations and source spans. Validate before lowering to machine-specific representations.

## Alternatives and verification

Direct AST emission ties language semantics to one backend. Compare a small reference evaluator with optimized and unoptimized results, including overflow.
