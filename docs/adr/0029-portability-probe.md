# ADR-0029 — M2 portability experiment

Status — Experimental, 2026-12-19. Narrows ADR-0004 and ADR-0009 for the first differential test.

Lower a single pure function to a sequence of typed registers. Restrict inputs, locals and result to i32. Keep source ranges and verify definitions, operand types and return type before evaluation or emission. Reject other M1 constructs. No direct source text, user identifiers or imports reach the backend.

Compare a reference evaluator to checked Rust source compiled by the pinned rustc for Linux x86_64 GNU and wasm32-wasip1. This temporary backend delegates ABI and linking to Rust. A direct LLVM backend would increase the current dependency surface and requires separate conformance work. Keep compilation and execution in an explicit harness for trusted fixtures, outside normal checking.

Acceptance requires equal outputs on identical inputs in both optimization profiles, including overflow. A successful example establishes no general target certification. Negative quantities remain a domain rule for M3.
