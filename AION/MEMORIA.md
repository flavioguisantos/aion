# Memória operacional da AION

**Revisão 163 · 2026-12-28 · M5 parcial, E41 publicada e CI aprovada · [Registro 76](HISTORICO.md)**

Objetivo permanente — Uma linguagem portátil para back-end, front-end, desktop e mobile, com compilador independente de IA. Reutilizar o domínio em Linux, Windows, macOS, navegador, WASI, Android e iOS. AION é nome provisório.

## Ponto de retomada

- Entregue na documentação — plano em 34 módulos, pesquisa organizada em nove notas e matriz inicial com 50 referências. [Índice](README.md).
- Aprovado — pesquisa comparativa antes da gramática v0 e orquestrador opcional com nove papéis selecionados por tarefa no M5. [Decisões e tarefas](CONTROLE.md).
- Em aberto — recursos entre pacotes, permissões, concorrência, nome definitivo e licença.
- [CLI 0.2.0](../README.md) em Rust 1.90.0. Verificação semântica por padrão (JSON 1.1), legado via --syntax-only (1.0). [Registro 7](HISTORICO.md) contém os comandos básicos.
- P02–P04 concluídas. [50 fichas](design/FEATURE_COMPARISON_MATRIX.md) e [23 ferramentas em sete grupos](design/TOOL_COMPARISON.md) com validação documental. Experimentos e benchmarks pendentes.
- **P05 concluída** — [12 decisões](design/V0_DECISIONS.md), [sintaxe 0.1](../docs/language/spec.md) delimitada e três testes novos. Nenhuma tarefa ativa.
- **M0 a M2 publicados** — CI aprovada em 935017d, dc06aaa e 0a2d8dc no remoto flavioguisantos/aion. [Prova Linux/WASI](../examples/shared-cart/README.md) restrita a uma função aritmética i32. Preservar .local-tools/wsl-aion e hello/.
- **E04 publicada em d7bc483** — M3 parcial. Movimentos, empréstimos e efeitos estáticos. 27 testes por host e CI aprovada no Windows e no Ubuntu. Se houver erro de certificado no push, consultar o registro 12.
- **E05 publicada em d9e50ed** — [pacotes locais](../docs/adr/0007-package-integrity.md), imports públicos e lockfile. CI aprovada.
- **E06 publicada em 64a821e** — [carrinho compartilhado](../examples/shared-cart/README.md) com perfis e adaptadores experimentais Linux e WASI. CI aprovada.
- **E07 publicada em 87d49bc** — [gate experimental](../docs/adr/0021-release-gate.md) com candidatos reproduzíveis no Ubuntu isolado e bloqueio de teste falho. CI aprovada.
- **E08 publicada em 72444c9** — [M3 experimental concluído](plano/29_ROADMAP.md). Liberação determinística para módulo único com host Rust em Linux e WASI. CI aprovada.
- **E09 publicada em 640df3a** — [Servidor HTTP de desenvolvimento](../docs/adr/0010-http-lifecycle.md) local no Linux GNU x86_64. CI aprovada.
- **E10 publicada em dcd7ea3** — [Cotação HTTP](../docs/adr/0024-cart-contract.md) e pricing compartilhado. CI aprovada.
- **E11 publicada em c1d7e58** — [Worker de cotação](../docs/adr/0030-local-worker.md) com reenvio idempotente. CI aprovada.
- **E12 publicada em 9349e58** — [Auditoria offline](../docs/adr/0031-server-audit.md) do lock, permissões e 33 dependências externas do servidor. CI aprovada.
- **E13 publicada em 04a9ad8** — [Testes do servidor pela CLI](../docs/adr/0032-server-tests.md) com cinco verificações e relatório JSON. CI aprovada.
- **E14 publicada em 1b6d542** — [Consulta OSV](../docs/adr/0033-server-advisories.md) e atualização de serde_json para 1.0.157. CI aprovada.
- **E15 publicada em 8de0c7b** — [SBOM CycloneDX](../docs/adr/0016-server-sbom.md) do servidor. CI aprovada.
- **E16 publicada em 5518388** — [OCI Linux x86_64](../docs/adr/0016-server-sbom.md#e16-local-image) estático, dois builds idênticos. Amostra em target/e16. CI e Docker aprovados.
- **E17 publicada em 5afd237** — [servidor e OCI nativos](../docs/adr/0027-linux-server-targets.md) para Linux GNU x86_64 e ARM64. 45 testes Windows e 49 Ubuntu x86_64. CI aprovada, inclusive ARM64 e Docker.
- **E18 publicada em b83c6cc · M4** — [Índice OCI local](../docs/adr/0027-linux-server-targets.md#e18-local-multi-platform-index) para amd64 e arm64. CI aprovada com as duas imagens nativas. Layout da CI e remontagem local idênticos. [Registro 29](HISTORICO.md).
- **E19 publicada em 3b6a9b6 · M4** — [Kubernetes local](../docs/adr/0017-local-kubernetes.md). CI aprovada, com Service, três réplicas, limites e saída limpa testados no kind amd64.
- **E20 publicada em 157beb1 e baf6a28 · M4 experimental concluído** — [Métricas de aplicação](../docs/adr/0017-local-kubernetes.md#application-metrics) confirmadas nas três réplicas no kind amd64. [Aceite](plano/29_ROADMAP.md#aceite-experimental-de-m4-em-2026-12-20).
- **E21 publicada em 0f5918d · M5 parcial** — [Base MCP stdio](../docs/adr/0006-mcp-boundary.md) com três ferramentas sobre dados embutidos e duas revisões do protocolo. CI aprovada no Windows e nos dois Linux.
- **E22 publicada em aae1972 · M5 parcial** — [Inspeção de projeto por MCP](../docs/adr/0006-mcp-boundary.md#workspace-snapshot) de um manifesto por workspace autorizado. [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50803126493) no Windows, Linux amd64 e arm64 e índice OCI.
- **E23 publicada em de176d1 · M5 parcial** — [Planejador local dos nove papéis](../docs/adr/0034-workflow-plan.md) implementado pelo GPT-6.3 Astra com esforço alto. 51 testes Rust no Windows, 53 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50805481150).
- **E24 publicada em 3bbbe87 · M5 parcial** — [Estado e transições manuais do fluxo local](../docs/adr/0035-workflow-state.md) implementados pelo GPT-6.3 Astra com esforço alto. 58 testes Rust no Windows, 61 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50807908972).
- **E25 publicada em 078febd · M5 parcial** — [Referências de evidência nos gates](../docs/adr/0036-workflow-evidence.md) implementadas pelo GPT-6.3 Astra com esforço alto. Migração validada com estado real da E24. 62 testes Rust no Windows, 65 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50810013865).
- **E26 publicada em d5589f9 · M5 parcial** — [Reabertura manual](../docs/adr/0037-workflow-retry.md) com até três tentativas por papel. Migração para 1.2 validada com estados reais 1.0 e 1.1. GPT-6.3 Astra com esforço alto. 66 testes Rust no Windows, 69 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50860802895).
- **E27 publicada em dea3fb1 · M5 parcial** — [Pausa e retomada manual](../docs/adr/0038-workflow-pause.md) com migração para 1.3 verificada em estados reais 1.0, 1.1 e 1.2. GPT-6.3 Astra com esforço alto. 70 testes Rust no Windows, 73 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50862602476).
- **E28 publicada em 2a0b516 · M5 parcial** — [Cancelamento manual](../docs/adr/0039-workflow-cancel.md) com migração para 1.4 verificada em estados reais 1.0 a 1.3. GPT-6.3 Astra com esforço alto. 73 testes Rust no Windows, 76 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50865638874).
- **E29 publicada em c18a39f · M5 parcial** — [Referências de artefatos por entrega](../docs/adr/0040-workflow-artifacts.md) com migração para 1.5 verificada em estados reais 1.0 a 1.4. GPT-6.3 Astra com esforço alto. 77 testes Rust no Windows, 80 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50870106823).
- **E30 publicada em aa6ac03 · M5 parcial** — [Relatório de auditoria](../docs/adr/0041-workflow-report.md) verificado em estados reais 1.0 a 1.5. GPT-6.3 Astra com esforço alto. 81 testes Rust no Windows, 84 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50872293715).
- **E31 publicada em 8cb4598 · M5 parcial** — [`workflow.report` por MCP](../docs/adr/0006-mcp-boundary.md#workflow-snapshot) com `--workflow`. Paridade com a CLI nos estados reais 1.0 a 1.5 e nas duas revisões MCP. GPT-6.3 Astra com esforço muito alto. 82 testes Rust no Windows, 85 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50877728876).
- **E32 publicada em cddbcad · M5 parcial** — [Interoperabilidade stdio](../docs/adr/0006-mcp-boundary.md#limits-and-verification) com SDK MCP 2.4.0 nas duas revisões após correção dos campos de cache. GPT-6.2 Sol com esforço alto. 82 testes Rust no Windows, 85 no Ubuntu e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/50918947426).
- **E33 publicada em 8026e9c · M5 parcial** — [Demonstração manual com `hello-api`](../README.md#run-the-manual-workflow-with-hello-api), recuperação após falha da sonda e relatórios CLI/MCP equivalentes. 82 testes Rust no Windows, 85 no Ubuntu e [CI aprovada com evidências em amd64 e ARM64](https://github.com/flavioguisantos/aion/actions/runs/51985291144).
- **E34 publicada em d7468a9 · M5 parcial** — [Contrato de execução isolada dos papéis](../docs/adr/0042-workflow-execution.md) com autorização explícita, limites e recuperação. [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52144575191).
- **E35 publicada em a900333 · M5 parcial** — [Admissão em memória](../crates/aion-cli/src/workflow/admission.rs) com 11 testes novos, suítes Windows e Ubuntu aprovadas e [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52147507547).
- **E36 publicada em fd6e293 · M5 parcial** — [Contrato de reserva durável e recuperação do supervisor](../docs/adr/0043-workflow-reservation.md). [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52151202734).
- **E37 publicada em 7a0ca68 · M5 parcial** — [Modelo sintético em memória](../docs/adr/0043-workflow-reservation.md#executable-model-e37). 20 testes novos e suítes Windows e Ubuntu aprovadas. [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52185925988).
- **E38 publicada em 17ea139 · M5 parcial** — [Protocolo de prova isolada de persistência e cercamento](../docs/adr/0044-supervisor-storage-proof.md). [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52190186568).
- **E39 publicada em 1106656 · M5 parcial** — [Ensaio de queda de escritores](../tests/supervisor_storage.py) com cinco casos, dez execuções em ext4 e regressões Windows e Ubuntu aprovadas. [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52295219817).
- **E40 publicada em 3b6d031 · M5 parcial** — [Modelo de perda de estado volátil](../tests/supervisor_powercut.py), quatro cenários com dois cortes cada e 16 controles negativos. Suítes Windows e Ubuntu aprovadas. [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52297156440).
- **E41 publicada em 1a901f1 · M5 parcial** — [Backend NBD calibrado e guest ext4](../docs/adr/0044-supervisor-storage-proof.md#disposable-ext4-guest-trial-e41), com dois cortes por caso antes de publicar e após sincronizar o diretório. Regressões Windows e Ubuntu aprovadas. [CI aprovada](https://github.com/flavioguisantos/aion/actions/runs/52303170510). Próximo recorte, produzir os dois desfechos possíveis da publicação incerta no guest.

## Regra permanente D13 — seleção automática por tarefa

A partir da E18, aplicar [a matriz e o fluxo de delegação](MODELOS.md). Antes da execução, informar e registrar modelo, raciocínio e justificativa. Acionar automaticamente o subagente escolhido sem aguardar aprovação da escolha. A sessão principal valida, registra a execução e eventuais substituições e encerra a tarefa. Preservar permissões específicas para ações sensíveis e manter D13 ao resumir.

## Regra permanente D12 — commit e push por fase

Ao final de cada fase, validar, atualizar os registros, revisar o diff e incluir apenas os arquivos da fase. Fazer commit separado e push para a branch de trabalho no remoto do projeto (atualmente origin/main). Confirmar o SHA remoto e verificar a CI. Registrar falhas e retomar envios pendentes antes de considerar a publicação concluída. Sem force push. O Git identifica o próprio commit, seu SHA e resultado da CI entram no registro seguinte. Preservar D12 ao resumir.

## Regra permanente D10 — alerta sonoro do Windows

Ao concluir cada tarefa, mesmo sem ação humana pendente, e ao pausar por bloqueio que exija intervenção, tocar quatro vezes pelo console da sessão Windows do usuário. O usuário ouviu Console.Beep, mas não ouviu SoundPlayer. Usar o PowerShell fora da sandbox com a autorização apropriada. Preservar volume, mudo e foco. Se indisponível, avisar no chat. Manter D09 e D10 ao resumir.

```powershell
for ($i = 0; $i -lt 4; $i++) { [Console]::Beep(1000, 400); if ($i -lt 3) { Start-Sleep -Milliseconds 200 } }
```

## Regra permanente D09 — registrar todo o trabalho

Toda sessão do Codex deve registrar o que fizer neste projeto, inclusive pesquisa, decisões, alterações, testes, falhas, correções e atividades sem mudança de código. O objetivo é permitir a consulta do estado atual a qualquer momento.

1. Antes de iniciar, registrar no [controle](CONTROLE.md) ID, responsável, data, escopo, arquivos previstos e estado.
2. A cada avanço relevante, bloqueio, pausa ou conclusão, atualizar a tarefa e acrescentar ao [histórico](HISTORICO.md) ações, arquivos, evidências, comandos e resultados aplicáveis, limitações e próxima ação. Identificar explicitamente o que não foi testado.
3. Atualizar esta memória por último com revisão, data, situação dos marcos, tarefa ativa ou próxima e ligação para o registro. Manter a regra D09 ao resumir. Uma tarefa só está encerrada quando os registros refletem o resultado real.

Antes de editar, reler a revisão e conciliar mudanças de outras sessões. Não gravar segredos, histórico integral de chat ou aprovações presumidas.
