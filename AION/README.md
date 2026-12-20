# AION · Plano modular

[Memória para retomar](MEMORIA.md) · [Tarefas e decisões](CONTROLE.md) · [Histórico](HISTORICO.md) · [Instruções do Codex](../AGENTS.md)

AION pretende compartilhar a lógica de aplicações entre servidores, navegadores, desktop e mobile. A prova será executar o mesmo domínio em ambientes diferentes, com adaptadores locais e resultados verificáveis.

**Como consultar** — Os módulos abaixo substituem o [plano V2.1 preservado](../AI_NATIVE_CODEX_MASTER_PLAN_V2.md) para manutenção. A numeração original foi mantida. Referências como §17.5 apontam para a subseção 17.5 do arquivo 17. Comandos, exemplos e APIs são propostas até sua verificação. Um arquivo de planejamento não concede permissão de execução.

[D13 — Modelos e raciocínio por tarefa](MODELOS.md) · Seleção automática de subagentes a partir da E18.

## Design e pesquisa M0.1

- [P05 — Decisões e conflitos da gramática v0](design/V0_DECISIONS.md) · [EBNF vigente](../docs/language/spec.md)

- [Matriz de referências e hipóteses](design/FEATURE_COMPARISON_MATRIX.md)
- [M0.1 — Pesquisa comparativa e design da linguagem](design/LANGUAGE_RESEARCH.md)
- [P04 — Comparação de 23 ferramentas em sete grupos](design/TOOL_COMPARISON.md)
- [Princípios de design](design/LANGUAGE_DESIGN_PRINCIPLES.md)
- [Propostas de sintaxe](design/SYNTAX_PROPOSALS.md)
- [Modelo de memória](design/MEMORY_MODEL.md)
- [Concorrência e ciclo de vida](design/CONCURRENCY_MODEL.md)
- [Efeitos e capacidades](design/EFFECT_SYSTEM.md)
- [Abstração de plataforma](design/PLATFORM_ABSTRACTION.md)
- [Evolução da linguagem](design/LANGUAGE_EVOLUTION.md)

## Plano de engenharia

### Fundamentos e produto
- [0. Instrução principal para o Codex](plano/00_REGRAS.md)
- [1. Visão do produto](plano/01_VISAO.md)
- [2. Arquitetura de referência](plano/02_ARQUITETURA.md)
- [3. Stack e decisões iniciais](plano/03_STACK.md)
- [4. Design inicial da linguagem](plano/04_LINGUAGEM.md)
- [5. Manifesto e bibliotecas](plano/05_MANIFESTO.md)
- [6. CLI e interfaces](plano/06_CLI.md)
- [7. MCP para Codex e outras IAs](plano/07_MCP.md)
- [8. Orquestrador com nove agentes especializados](plano/08_AGENTES.md)

### Operação, governança e primeiro aceite
- [9. Containers, Kubernetes e operação](plano/09_CONTAINERS.md)
- [10. Estratégia de testes e segurança](plano/10_TESTES.md)
- [11. Estrutura inicial do repositório](plano/11_REPOSITORIO.md)
- [12. Estratégia de entrega](plano/12_ESTRATEGIA.md)
- [13. Backlog inicial de arquitetura e compilação](plano/13_BACKLOG.md)
- [14. Critérios de qualidade e governança open source](plano/14_GOVERNANCA.md)
- [15. Autorização para iniciar](plano/15_AUTORIZACAO.md)
- [16. Definição de pronto do primeiro incremento](plano/16_ACEITE.md)

### Compilador, plataformas e ferramentas
- [17. Matriz de plataformas, runtimes e produtos](plano/17_TARGETS.md)
- [18. Arquitetura interna de compilação](plano/18_COMPILADOR.md)
- [19. CLI única para desenvolvimento e distribuição](plano/19_CLI_DESIGN.md)
- [20. Projeto e manifesto unificados](plano/20_PROJETO.md)
- [21. SDK web e modelo de interface](plano/21_WEB.md)
- [22. Desktop multiplataforma](plano/22_DESKTOP.md)
- [23. Android: SDK, build e distribuição](plano/23_ANDROID.md)
- [24. iOS: SDK, build, assinatura e distribuição](plano/24_IOS.md)
- [25. OCI, Docker, pods e Kubernetes: especificação de primeira classe](plano/25_OCI_KUBERNETES.md)
- [26. Sistema de bibliotecas e contribuições](plano/26_PACOTES.md)
- [27. MCP e agentes integrados: contrato técnico](plano/27_MCP_CONTRATO.md)

### Qualidade e execução
- [28. Testes obrigatórios e gates de release](plano/28_RELEASE.md)
- [29. Roadmap expandido e dependências](plano/29_ROADMAP.md)
- [30. Backlog de ADRs adicionais](plano/30_ADR_BACKLOG.md)
- [31. Primeira sequência de trabalho](plano/31_PRIMEIRO_INCREMENTO.md)
- [32. Prompt mestre atualizado para o Codex](plano/32_PROMPT_CODEX.md)
- [33. Lista final de requisitos de produto](plano/33_REQUISITOS.md)

## Onde registrar mudanças

- Decisões de produto e pesquisa ficam em [controle](CONTROLE.md). Registros técnicos formais passam a ter ADR próprio quando criados.
- Contratos de portabilidade e compilação pertencem a §§17–18, CLI e projeto a §§19–20, MCP a §27, certificação a §28 e dependências a §29. Atualizar referências resumidas quando mudar um contrato.
- Para retomar, ler a memória e somente os módulos necessários. Para auditar cobertura, conferir os 34 números do plano e os nove documentos de design.
