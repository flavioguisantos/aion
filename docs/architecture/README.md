# Architecture

`aion-cli` parses arguments and owns bounded file reads, scaffolding and JSON serialization. `aion-syntax` borrows source text, reads one token at a time, builds an AST with source spans, and returns either a complete tree or diagnostics. No filesystem or platform SDK is needed by the syntax library.

The first increment consolidates lexer, parser, AST and diagnostics into modules of two crates. The CLI embeds the template at build time. The checker accepts one file independently of the generated manifest. The manifest and target schemas cover only initial examples.

Grammar 0.2 shares the token reader with the baseline, with additional operators enabled. A bounded precedence parser builds expression trees. The checker collects signatures before checking function bodies and uses separate maps for functions and locals.

The M3 project resolver checks local dependencies before consumers. The [linked probe](../adr/0023-library-profiles.md) inlines scalar calls into the register IR, checks the lock before evaluation or emission and selects a process adapter by explicit target.

The [resource probe](../adr/0003-memory.md) uses the checked single-module AST directly. Mapping ownership to Rust bindings retains typed loans and drop order without adding host objects to the scalar register IR.

The M2 probe in `aion-ir` lowers one checked function into typed registers. Each instruction records its source span. Validation checks register definition order, operand types, parameter indices and result type. Immutable names map to registers. Lowering preserves left-to-right evaluation, including failure in unused initializers. Both the evaluator and emitter require validated instructions. See [decisions](../adr/README.md), [milestones](../../AION/plano/29_ROADMAP.md) and [threat model](../security/threat-model.md).
