# 8. Orquestrador com nove agentes especializados

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

O fluxo de referência passa por **Analista → Arquiteto → Desenvolvedor → QA → Security & Release**. O orquestrador seleciona os papéis aplicáveis e integra quatro especialistas sob demanda, conforme a seção 27.2. Os nove papéis podem compartilhar um modelo. A coordenação pertence à ferramenta e a CLI continua utilizável sem agentes.

| Agente | Entrega | Gate |
|---|---|---|
| Analista | requisitos, casos de uso, critérios de aceite, dúvidas | requisitos verificáveis; ambiguidades críticas resolvidas |
| Arquiteto | ADR, módulos, interfaces, capacidades, dependências | arquitetura e riscos registrados |
| Desenvolvedor | código, testes unitários, contratos | `check` e testes locais passam |
| QA | integração, regressão, propriedades, resultados | critérios de aceite cobertos; testes obrigatórios passam |
| Security & Release | auditoria, SBOM, build, pacote, relatório | policy gate aprovado e consentimento para ações externas |
| Designer UX/UI | fluxos, componentes, estados e acessibilidade | QA verifica as interações e os critérios de acessibilidade nos destinos afetados |
| Especialista em Banco de Dados | modelo persistente, consultas, índices e migrações | testes de integridade, migração e recuperação em base descartável |
| DevOps | infraestrutura, CI/CD, imagens e configuração de ambientes | pipeline validado em isolamento e procedimento de reversão testado |
| Documentador | guias, referência de APIs, exemplos e notas de versão | exemplos verificados e documentação compatível com a versão entregue |

- Cada etapa recebe artefatos versionados, não apenas histórico de chat.
- Estado persistido com `workflow_id`, etapa, entradas, saídas, tentativas, aprovações e hashes dos artefatos.
- Transições somente após critérios objetivos; se falhar, devolver ao agente responsável com diagnóstico e limite de tentativas.
- Perguntas ao usuário quando decisões de negócio, segurança ou custo forem ambíguas.
- Modos `express`, `standard`, `critical`: variam profundidade/revisões; **nunca desabilitam verificações fundamentais de segurança**.
- Auditoria independente do código gerado; o agente que escreve não é a única fonte de aprovação.
- Evitar loops infinitos; usar budgets de tokens, tempo e custo.
