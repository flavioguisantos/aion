# 2. Arquitetura de referência

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

```text
User / Codex / other AI clients
       | CLI / SDK / MCP (permissioned)
       v
Project controller + workflow state + audit log
       |       |         |
       |       |         +-- Agent orchestration (optional)
       |       +------------ Package resolver / local registry / lockfile
       v
Compiler driver -> Lexer/Parser -> AST -> Name resolution -> Type/effect checker
       -> Borrow/ownership checker -> typed IR -> optimization -> backend
                                                       |          |
                                                    LLVM native  WASM (later)
       |
       +-- Test runner / contracts / property tests / fuzz targets
       +-- Security checks / SBOM / provenance / signing integration
       +-- OCI packaging / Kubernetes templates / observability SDK
```

**Separação de responsabilidades:** linguagem define semântica; compilador valida e produz binários; toolchain organiza build/test/package; MCP oferece ferramentas; agentes gerenciam requisitos e correções. O binário produzido não depende do MCP ou de um modelo de IA.
