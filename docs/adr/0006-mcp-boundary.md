# ADR-0006 — MCP boundary

Status — Proposed

## Direction

Start with local stdio and typed requests to the same services as the CLI. Reject arbitrary shell input. Scope each workspace and record approvals and limits.

## Alternatives and verification

A remote service would introduce authentication and network exposure. Test path escapes, malformed input and cancellation in M5.
