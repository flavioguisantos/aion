# ADR-0005 — Capabilities

Status — Static declarations implemented experimentally, enforcement proposed

## Direction

Require explicit effect sets on each function and check inclusion on every call edge. This handles recursion without expanding a call graph. Diagnostics point to the call and the callee declaration. Explicit signatures keep requirements visible across API boundaries at the cost of repeating annotations. Effects confer no authority.

Check transitive effects against product permissions and target capabilities. Enforce runtime access separately in the host sandbox.

## Alternatives and verification

Manifest-only checks cannot constrain foreign code. Verify denied reads, indirect networking and revoked permissions before enabling external effects.
