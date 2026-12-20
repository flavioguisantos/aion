# Architecture

`aion-cli` parses arguments and owns bounded file reads, scaffolding and JSON serialization. `aion-syntax` borrows source text, reads one token at a time, builds an AST with source spans, and returns either a complete tree or diagnostics. No filesystem or platform SDK is needed by the syntax library.

The first increment consolidates lexer, parser, AST and diagnostics into modules of two crates. The CLI embeds the template at build time. The checker accepts one file independently of the generated manifest. The manifest and target schemas cover only initial examples.

Future phases introduce name resolution, type and effect analysis, validated IR and per-target backends. See [decisions](../adr/README.md), [milestones](../../AION/plano/29_ROADMAP.md) and [threat model](../security/threat-model.md).
