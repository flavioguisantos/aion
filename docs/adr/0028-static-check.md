# ADR-0028 — Single-module static analysis

2026-12-19 · Local M1 implementation · Language prototype 0.2

Extend ADR-0002 with a separate syntax entry point sharing the token reader. Preserve the original parser and expose it through `check --syntax-only`. The default check now rejects unresolved names and type errors. Clients requiring syntax 0.1 and report 1.0 must opt into that compatibility mode. The default report uses version 1.1 and scope `semantic`, including on early failures.

Use a declaration pass for function signatures and lexical scopes for values. Resolve each initializer before inserting the new name. Distinguish variables from functions by call syntax. Use contextual `var` and `if` at statement boundaries so existing locals of those names still work. Reserve true and false as values in 0.2. Rename conflicting locals or use syntax-only during migration. Prefer two explicit primitive types over general inference, terminal branches over an implicit missing return, and bounded expression depth over unrestricted recursion.

Verify by CLI conformance, versioned report contracts, deterministic diagnostics, malformed input tests and cross-host checks. No code generation or evaluation. Revisit depth limits, richer control flow and typed lowering before extending the backend.
