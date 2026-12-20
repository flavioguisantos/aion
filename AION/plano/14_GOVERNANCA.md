# 14. Critérios de qualidade e governança open source

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

- `main` protegida, PR obrigatória, code review e CI.
- Versionamento semântico de toolchain, edições da linguagem e schemas; política de depreciação.
- RFC/ADR para mudanças de sintaxe, tipos, memória, ABI e segurança.
- Pacotes de terceiros não entram automaticamente na stdlib; critérios de manutenção e compatibilidade.
- Política de disclosure de vulnerabilidades em `SECURITY.md`.
- Licença open source escolhida explicitamente pelo mantenedor; evitar assumir Apache/MIT como decisão final.
- Documentar plataforma, dependências e custos de CI; evitar depender de serviços pagos no fluxo básico.
