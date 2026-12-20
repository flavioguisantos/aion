# 32. Prompt mestre atualizado para o Codex

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

**M0.1** integra o M0. Antes de fechar a gramática v0, concluir a [pesquisa comparativa](../design/LANGUAGE_RESEARCH.md) e registrar as escolhas em [controle](../CONTROLE.md). A pesquisa pode ocorrer durante o planejamento.

```text
Read AGENTS.md, AION/MEMORIA.md and the relevant modules listed in AION/README.md.
Check the M0.1 research gate before freezing syntax. Implementation requires explicit approval.
Mission: build AION so one portable domain module can compile for servers,
browsers, desktop and mobile. Use the shared-cart acceptance tests in §17.5.
Keep the compiler independent of AI and platform SDKs in its frontend.
Provide a small core, explicit platform adapters, a typed IR,
extensible target backends, package ecosystem, MCP adapter and a dynamically routed nine-agent
development workflow. Long-term targets: native server, workers, OCI/Kubernetes,
Wasm/web with Vite-like development server, Windows/macOS/Linux desktop,
Android APK/AAB and iOS app/IPA. Do not conflate Vite, Node.js or Python with
native target formats. Respect OS SDK, ABI, signing and platform constraints.

First:
1. Inspect existing repository and report what is already implemented.
2. Follow the dependency-aware roadmap in §29 and identify
   architectural decisions that must be made now to avoid target lock-in.
3. Draft ADR-0001 through ADR-0009, marking unresolved choices as proposals.
4. Break M0 and the smallest M1 vertical slice into issues/tasks with objective
   acceptance criteria, files, tests and estimated risks.
5. Ask only genuinely blocking questions; record other assumptions in ADRs.

Then implement ONLY M0 plus the smallest verified M1 vertical slice:
- Cargo workspace, toolchain pin, CI, format/lint/test.
- aion CLI with `new` and `check --json` (minimum viable subset).
- lexer/parser, AST spans, basic diagnostics with stable error codes.
- compile-pass/compile-fail fixtures and schema tests.
- README, AGENTS.md, docs/architecture, ADRs and target roadmap.

Never report planned backends, HMR, Android/iOS packaging, MCP, agents,
memory safety or Kubernetes support as working until tested end-to-end.
Do not bypass gates or silently skip failing tests.
No secrets in code, logs or generated artifacts.
No publication, remote deployment, signing with user credentials, destructive
operations or paid services without explicit user approval.

At the end of every increment, provide:
- implemented vs planned features;
- changed files and architectural decisions;
- exact commands run and actual outcomes;
- passing/failing/skipped tests with reasons;
- known security gaps and platform limitations;
- next smallest task and its acceptance criteria.
```
