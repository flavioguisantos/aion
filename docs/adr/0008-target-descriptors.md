# ADR-0008 — Target descriptors

Status — Proposed

## Direction

Separate build host, product, execution target and packaging. Validate descriptors before choosing an adapter. Use built-in adapters until a versioned ABI is justified.

## Alternatives and verification

Dynamic plugins widen the trust boundary. The initial descriptor schema is a planning subset. Test unsupported host and ABI combinations before code generation.
