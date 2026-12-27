# Controle de decisões e entregas

[Memória](MEMORIA.md) · [Histórico](HISTORICO.md) · [Marcos e dependências](plano/29_ROADMAP.md)

## Decisões de planejamento

| ID | Estado | Escopo e origem |
|---|---|---|
| D01 | Diretriz do usuário | Portabilidade como objetivo central. [Destinos e prova compartilhada](plano/17_TARGETS.md) |
| D02 | Aprovado pelo usuário | [Nove agentes](plano/08_AGENTES.md) selecionados [por tarefa](plano/27_MCP_CONTRATO.md) no M5 |
| D03 | Aprovado pelo usuário | Pesquisa comparativa M0.1 antes da gramática, matriz, nove notas e cinco classificações |
| D04 | Aprovado pelo usuário | Material modular e memória persistida na raiz do projeto |
| D05 | Proposta técnica | Rust para toolchain, IR própria, Linux e WASI em M2. Formalizar [ADRs iniciais](plano/13_BACKLOG.md) |
| D06 | Parcial · P05 | [Sintaxe 0.1 delimitada](design/V0_DECISIONS.md). Tipagem, ownership, efeitos, concorrência e desenho da UI seguem em evolução |
| D07 | Pendente | Escolha de licença pelo mantenedor e validação do nome antes de divulgação |
| D08 | Autorizado pelo usuário | Iniciar E01 localmente, mantendo a gramática experimental durante M0.1 |
| D09 | Regra permanente do usuário | Registrar todo trabalho do projeto desde o início, a cada avanço, pausa e encerramento, conforme a [memória](MEMORIA.md) |
| D10 | Regra permanente revisada | Quatro toques de alerta via console do Windows ao concluir cada tarefa ou ao pausar por bloqueio que exija intervenção |
| D11 | Autorizado pelo usuário | Ubuntu 24.04 isolado no WSL, com ferramentas apenas nessa distribuição para validação Linux |
| D12 | Regra permanente do usuário | Ao concluir cada fase, fazer commit e push da fase, verificar o remoto e registrar falhas |
| D13 | Regra permanente do usuário | [Escolha e delegação automáticas](MODELOS.md) a partir da E18. Informar modelo e raciocínio e prosseguir sem aprovação da escolha |

As aprovações D01–D04 tratam da direção e da documentação. Registrar novas decisões com ID, origem e escopo. Em caso de substituição, referenciar o ID anterior. Os [27 assuntos de ADR](plano/30_ADR_BACKLOG.md) começam na [seção 13](plano/13_BACKLOG.md) e já têm [nove registros iniciais](../docs/adr/README.md).

## Quadro de tarefas

| ID | Estado | Entrega e critério de conclusão |
|---|---|---|
| P01 | Concluída | Estrutura modular, índice, memória e matriz inicial. Ver [registro 1](HISTORICO.md) |
| P02 | Concluída · [Ruby](design/evidencias/L25.md) e [Crystal](design/evidencias/L31.md) | Fichas L25 e L31 com fonte, limitação, comparação e classificação fundamentada |
| P03 | Concluída · Codex · 2026-12-19 | [Oito fichas e síntese](design/LANGUAGE_RESEARCH.md) para L01, L26–L29, L35, L36 e L43. Registro 3 |
| P04 | Concluída · Codex · 2026-12-19 | [50 fichas e síntese](design/LANGUAGE_RESEARCH.md), [23 ferramentas em sete grupos](design/TOOL_COMPARISON.md), sobreposições consolidadas e adiamentos justificados. Registro 5 |
| P05 | Concluída · Codex · 2026-12-19 | [Revisão de v0](design/V0_DECISIONS.md), especificação, ADR-0002 e testes de compatibilidade. M0.1 documental concluído. Registro 6 |
| E01 | M0 concluído · 2026-12-19 | [GitHub Actions 935017d](https://github.com/flavioguisantos/aion/actions/runs/50568646586) aprovado em Windows e Ubuntu |
| E02 | M1 publicado · Codex · 2026-12-19 | dc06aaa, CI aprovada, 18 testes por host e 44 programas de conformidade |
| E03 | M2 experimental publicado · Codex · 2026-12-19 | 0a2d8dc, CI aprovada. [Carrinho Linux/WASI](../examples/shared-cart/README.md), cinco vetores, quatro builds e 21 testes por host |
| G01 | Concluída · Codex · 2026-12-20 | D12 em AGENTS e AION. E02 e E03 publicados separadamente |
| E04 | Publicada · M3 parcial · Codex · 2026-12-20 | d7bc483, CI aprovada. Verificação estática de propriedade, empréstimos e efeitos concluída. 27 testes por host. Registros 11 e 12 |
| E05 | Publicada · Codex · 2026-12-20 | d9e50ed, CI aprovada. Pacotes locais, imports públicos e aion.lock. 32 testes Windows, 33 Ubuntu. Registro 13 |
| E06 | Publicada · Codex · 2026-12-20 | 64a821e, CI aprovada. [Biblioteca e adaptadores](../examples/shared-cart/README.md), 12 vetores em quatro builds. 36 testes Windows e 37 Ubuntu. Registro 14 |
| E07 | Publicada · Codex · 2026-12-20 | 87d49bc, CI aprovada. [Candidatos reproduzíveis](../docs/adr/0021-release-gate.md) Linux/WASI. 37 testes Windows e 39 Ubuntu. Registro 15 |
| E08 | M3 experimental publicado · Codex · 2026-12-20 | 72444c9, CI aprovada. [Aceite](plano/29_ROADMAP.md), liberação determinística em Linux e WASI. Registro 16 |
| E09 | Publicada · M4 · Codex · 2026-12-20 | 640df3a, CI aprovada. [hello-api](../docs/adr/0010-http-lifecycle.md), HTTP local e SIGTERM no Linux x86_64. Registro 17 |
| E10 | Publicada · M4 · Codex · 2026-12-20 | dcd7ea3, CI aprovada. [Cotação HTTP](../docs/adr/0024-cart-contract.md) com pricing, 10 vetores, 41 testes Windows e 45 Ubuntu. Registro 18 |
| E11 | Publicada · M4 · Codex · 2026-12-20 | c1d7e58, CI aprovada. [Worker de cotação](../docs/adr/0030-local-worker.md), 16 entregas e um recibo. Registro 19 |
| E12 | Publicada · M4 · Codex · 2026-12-20 | 9349e58, CI aprovada. [Auditoria offline](../docs/adr/0031-server-audit.md), permissões, lock e 33 dependências externas. Registro 20 |
| E13 | Publicada · M4 · Codex · 2026-12-20 | 04a9ad8, CI aprovada. [Testes pela CLI](../docs/adr/0032-server-tests.md), cinco verificações por servidor. Registro 21 |
| E14 | Publicada · M4 · Codex · 2026-12-20 | 1b6d542, CI aprovada. [Consulta OSV](../docs/adr/0033-server-advisories.md), serde_json 1.0.157. Registro 22 |
| E15 | Publicada · M4 · Codex · 2026-12-20 | 8de0c7b, CI aprovada. [SBOM CycloneDX](../docs/adr/0016-server-sbom.md) do servidor. Registro 23 |
| E16 | Publicada · M4 · Codex · 2026-12-20 | 5518388, CI e Docker aprovados. [OCI](../docs/adr/0016-server-sbom.md#e16-local-image) Linux x86_64. Registro 24 |
| E17 | Publicada · M4 · Codex · 2026-12-20 | [Servidor e OCI nativos](../docs/adr/0027-linux-server-targets.md), 45 testes Windows e 49 Ubuntu x86_64. 5afd237, ARM64 e Docker aprovados na CI. Registros 25–26 |
| E18 | Publicada · M4 · Codex · 2026-12-20 | [Índice OCI local](../docs/adr/0027-linux-server-targets.md#e18-local-multi-platform-index) amd64 e arm64. Complexidade média, criticidade alta. GPT-6.2 Sol · médio (medium) integrou as imagens existentes e validou os descritores. b83c6cc e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50702344882). Registros 28–29 |
| E19 | Publicada · M4 · Codex · 2026-12-20 | [Kubernetes local](../docs/adr/0017-local-kubernetes.md). Complexidade alta, criticidade alta. GPT-6.2 Sol · alto (high) integrou CLI, servidor e manifests. 3b6a9b6 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50704263773). Registros 30–31 |
| E20 | M4 experimental publicado · Codex · 2026-12-20 | [Métricas do servidor no kind](../docs/adr/0017-local-kubernetes.md#application-metrics). Complexidade alta, criticidade alta. GPT-6.2 Sol · alto (high) integrou métricas, configuração, contratos e prova por réplica. 157beb1 e baf6a28 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50706344270). Registros 32–33 |
| E21 | Publicada · M5 parcial · Codex · 2026-12-20 | [Base MCP stdio](../docs/adr/0006-mcp-boundary.md) com três ferramentas de leitura. Complexidade alta, criticidade alta. GPT-6.3 Astra · alto (high). 0f5918d com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50707822352). Registros 34–35 |
| E22 | Publicada · M5 parcial · Codex · 2026-12-21 | [Inspeção de projeto por MCP](../docs/adr/0006-mcp-boundary.md#workspace-snapshot) em workspace autorizado. Complexidade e criticidade altas. GPT-6.3 Astra · muito alto (xhigh) para validar o limite de leitura. aae1972 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50803126493). Registros 36–37. |
| E23 | Publicada · M5 parcial · Codex · 2026-12-21 | [Planejador local dos nove papéis](../docs/adr/0034-workflow-plan.md). Complexidade e criticidade altas. GPT-6.3 Astra · alto (high) definiu o contrato do grafo e os testes dos 16 escopos. 51 testes Rust no Windows e 53 no Ubuntu. de176d1 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50805481150). Registros 38–39. |
| E24 | Publicada · M5 parcial · Codex · 2026-12-21 | [Estado persistente e transições manuais](../docs/adr/0035-workflow-state.md). Complexidade e criticidade altas. GPT-6.3 Astra · alto (high) para validar dependências, concorrência e recuperação da gravação. 58 testes Rust no Windows e 61 no Ubuntu. 3bbbe87 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50807908972). Registros 40–41. |
| E25 | Publicada · M5 parcial · Codex · 2026-12-21 | [Referências de evidência dos gates](../docs/adr/0036-workflow-evidence.md). Complexidade e criticidade altas. GPT-6.3 Astra · alto (high) validou a regra no replay e preservou fluxos existentes. 62 testes Rust no Windows e 65 no Ubuntu. 078febd com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50810013865). Registros 42–43. |
| E26 | Publicada · M5 parcial · Codex · 2026-12-21 | [Reabertura manual após falha](../docs/adr/0037-workflow-retry.md), três tentativas por papel e histórico compatível. Complexidade e criticidade altas. GPT-6.3 Astra · alto (`high`) para validar transições, replay e compatibilidade. 66 testes Rust no Windows e 69 no Ubuntu. d5589f9 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50860802895). Registros 44–45. |
| E27 | Publicada · M5 parcial · Codex · 2026-12-21 | [Pausa e retomada manual do fluxo inteiro](../docs/adr/0038-workflow-pause.md) com histórico e migração. Complexidade e criticidade altas. GPT-6.3 Astra · alto (`high`) para validar replay, revisões e concorrência. 70 testes Rust no Windows e 73 no Ubuntu. dea3fb1 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50862602476). Registros 46–47. |
| E28 | Publicada · M5 parcial · Codex · 2026-12-21 | [Cancelamento manual do fluxo inteiro](../docs/adr/0039-workflow-cancel.md), com estado terminal, histórico e migração. Complexidade e criticidade altas. GPT-6.3 Astra · alto (`high`) para validar replay e gravações concorrentes. 73 testes Rust no Windows e 76 no Ubuntu. 2a0b516 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50865638874). Registros 48–49. |
| E29 | Publicada · M5 parcial · Codex · 2026-12-21 | [Referências de artefatos por entrega planejada](../docs/adr/0040-workflow-artifacts.md) com `--artifact`. Complexidade e criticidade altas. GPT-6.3 Astra · alto (`high`) para validar a associação, o replay e a compatibilidade. 77 testes Rust no Windows e 80 no Ubuntu. c18a39f com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50870106823). Registros 50–51. |
| E30 | Publicada · M5 parcial · Codex · 2026-12-21 | [Relatório local de auditoria](../docs/adr/0041-workflow-report.md) com resultados, evidências e entregas por papel. Complexidade e criticidade altas. GPT-6.3 Astra · alto (`high`) para definir a projeção do histórico e validar legado e consistência. 81 testes Rust no Windows e 84 no Ubuntu. aa6ac03 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50872293715). Registros 52–53. |
| E31 | Publicada · M5 parcial · Codex · 2026-12-21 | [`workflow.report` por MCP](../docs/adr/0006-mcp-boundary.md#workflow-snapshot) para um fluxo autorizado na inicialização com `--workflow`. Complexidade e criticidade altas. GPT-6.3 Astra · muito alto (`xhigh`) para reutilizar e validar o limite de leitura local. 82 testes Rust no Windows e 85 no Ubuntu. 8cb4598 com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50877728876). Registros 54–55. |
| E32 | Publicada · M5 parcial · Codex · 2026-12-21 | [Interoperabilidade stdio com SDK Python MCP 2.4.0](../docs/adr/0006-mcp-boundary.md#limits-and-verification) nas duas revisões e correção dos campos de cache na revisão moderna. GPT-6.2 Sol · alto (`high`). Dependências fixadas por hash. 82 testes Rust no Windows e 85 no Ubuntu. cddbcad com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50918947426). Registros 56–57. |
| E33 | Publicada · M5 parcial · Codex · 2026-12-26 | [Demonstração manual com `hello-api`](../README.md#run-the-manual-workflow-with-hello-api), seleção, recuperação e consulta das evidências. Complexidade e criticidade altas. GPT-6.2 Sol · alto (`high`) na implementação inicial. Validação final pela sessão principal. 8026e9c com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/51985291144). Registros 58–59. |
| E34 | Contrato publicado · M5 parcial · Codex · 2026-12-27 | [Execução isolada dos papéis](../docs/adr/0042-workflow-execution.md) com autorização, limites e critérios de verificação. Complexidade e criticidade altas. GPT-6.3 Astra · muito alto (`xhigh`) definiu as fronteiras de segurança e a recuperação. `d7468a9` com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52144575191). Registros 61–62. |
| E35 | Publicada · M5 parcial · Codex · 2026-12-27 | [Admissão em memória](../crates/aion-cli/src/workflow/admission.rs). 11 testes novos e suítes completas do Windows e do Ubuntu isolado aprovados. Complexidade e criticidade altas. GPT-6.3 Astra · muito alto (`xhigh`) validou autorização e isolamento em dados sintéticos. `a900333` com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52147507547). Registros 63–64. |
| E36 | Contrato publicado · M5 parcial · Codex · 2026-12-27 | [Reserva durável e recuperação do supervisor](../docs/adr/0043-workflow-reservation.md) com transação única, limites e matriz de falhas. Complexidade e criticidade altas. GPT-6.3 Astra · muito alto (`xhigh`) definiu consumo atômico, concorrência e recuperação. `fd6e293` com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52151202734). Registros 65–66. |
| E37 | Validada localmente · M5 parcial · Codex · 2026-12-27 | [Modelo interno de reserva e recuperação](../docs/adr/0043-workflow-reservation.md#executable-model-e37). Complexidade e criticidade altas. GPT-6.3 Astra · muito alto (`xhigh`) validou atomicidade e recuperação sob falhas. 20 testes novos, 112 testes Rust no Windows e 115 no Ubuntu isolado. Publicação em curso. Registro 67. |
| C26 | Concluída · Codex · 2026-12-20 | Saldo de marcos e confirmação da E17 em controle, histórico e memória |
| P06 | Publicada · Codex · 2026-12-20 | D13 documentada e recomendações verificadas. b783cde com [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50683538081). Registros 27–28 |

Para iniciar uma tarefa, registrar ID, responsável, data, arquivos em edição e [campos de seleção D13](MODELOS.md). Se houver sessão ativa no mesmo escopo, conciliar alterações antes de escrever. Ao encerrar ou pausar, registrar resultado, falhas, evidências e próxima ação. Não marcar marco completo com critérios pendentes.
