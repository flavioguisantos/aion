# ADR-0005 — Capabilities

Status — Proposed

## Direction

Check transitive effects against product permissions and target capabilities. Enforce runtime access separately in the host sandbox.

## Alternatives and verification

Manifest-only checks cannot constrain foreign code. Verify denied reads, indirect networking and revoked permissions before enabling external effects.
