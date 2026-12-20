# ADR-0002 — Grammar and types

Status — Accepted for syntax 0.1 only · 2026-12-19

## Direction

Use an iterative handwritten parser with one-token lookahead for the small grammar. Require an explicit i32 return type and leave local inference to semantic analysis.

## Alternatives and verification

A parser generator becomes attractive if grammar conflicts grow. Keep lexer, parser and AST in one library until independent consumers justify extra crates.

The [M0.1 review](../../AION/design/V0_DECISIONS.md) selects the [existing grammar](../language/spec.md) as the initial compatibility baseline. Prefer initialized immutable locals. A future contextual mutable declaration avoids reserving an existing identifier. Defer optional shorthand and propagation syntax until their type rules are specified. Model absence and failure separately. No new syntax, ABI or schema changes are required here.

Maintain [syntax boundary tests](../../crates/aion-syntax/tests/v0.rs) separately from future name resolution tests. A semantic failure must remain distinguishable from a parse failure. Revisit this decision through a versioned ADR before changing accepted programs or reserving more names.
