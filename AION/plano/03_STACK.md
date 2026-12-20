# 3. Stack e decisões iniciais

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

- Implementação do compilador, CLI, package manager e MCP server: **Rust stable** (versões fixadas no repositório).
- Estrutura: monorepo Cargo workspace; testes unitários, integração e snapshots; `cargo fmt`, `clippy`, `cargo test`.
- Parsing: parser escrito à mão para gramática reduzida ou biblioteca bem mantida; registrar ADR comparativo.
- IR: IR tipada própria; **não acoplar AST diretamente ao LLVM**.
- Backend: começar com interpretador de IR **somente para testes de semântica**, ou codegen nativo mínimo; definir decisão por spike. Em seguida integrar LLVM por interface mantida e versões fixadas. Evitar prometer LLVM completo no primeiro sprint.
- Distribuição: Linux containers OCI; `docker buildx` e `kubectl` em CI e ambientes de teste.
- MCP: implementação compatível com especificação vigente, transporte stdio inicialmente; validação estrita de entradas e saídas; nenhum acesso amplo ao sistema de arquivos por padrão.
- Estado do orquestrador a partir de M5 em SQLite local, com migrações versionadas.
- Observabilidade: OpenTelemetry como integração posterior; logs estruturados desde o início.
- Testes de segurança: cargo-audit ou equivalente, verificação de licenças, SBOM, scanning de imagem e fuzzing; documentar limites de cada ferramenta.
