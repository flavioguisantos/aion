# 13. Backlog inicial de arquitetura e compilação

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

[Registros iniciais](../../docs/adr/README.md) criados. As decisões experimentais e propostas aguardam validação.

- [x] ADR-0001: Rust como implementação do toolchain.
- [x] ADR-0002: [gramática inicial v0](../../docs/adr/0002-grammar-and-types.md). A análise de tipos permanece no item do subconjunto tipado de M1.
- [x] [ADR-0003](../../docs/adr/0003-memory.md) — propriedade e empréstimos no verificador. Liberação em execução pendente.
- [ ] ADR-0004: typed IR e estratégia LLVM.
- [ ] ADR-0005: capabilities e sandbox enforcement.
- [ ] ADR-0006: MCP stdio, permissões e superfície de ferramentas.
- [x] [ADR-0007](../../docs/adr/0007-package-integrity.md) — pacotes e lockfile locais. Registro remoto, assinaturas e auditoria seguem pendentes.
- [x] Incluir ADR-0008 e ADR-0009 da seção 30 no M0 para orientar os dois destinos de M2.
- [x] Criar workspace Cargo e CI.
- [x] Criar schema de diagnósticos e testes de contrato.
- [x] Implementar lexer/parser e fixtures.
- [x] Implementar `aion check` com códigos de erro estáveis.
- [x] Implementar subset tipado e compile-pass/fail.
- [x] Prototipar IR e backend mínimo. [Prova Linux/WASI](../../examples/shared-cart/README.md).
- [x] [Gate local e relatório por destino](../../docs/adr/0021-release-gate.md) para o subconjunto M3. Promoção completa pendente conforme [§28](28_RELEASE.md).
