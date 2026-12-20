# ADR-0009 — Native and WebAssembly

Status — Proposed

## Direction

Prototype Linux x86_64 and WASI from the same IR in M2. Compare a pure shared-cart function and error cases. Record ABI, runtime and actual execution evidence.

## Alternatives and verification

Deferring a second target risks embedding native layout assumptions. Evaluate LLVM bindings in a separate spike. Browser integration requires its own M6 evidence.
