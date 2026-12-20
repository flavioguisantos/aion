# Memória operacional da AION

**Revisão 15 · 2026-12-19 · E01 validada localmente · [Registro 7](HISTORICO.md)**

Objetivo permanente — Uma linguagem portátil para back-end, front-end, desktop e mobile, com compilador independente de IA. Reutilizar o domínio em Linux, Windows, macOS, navegador, WASI, Android e iOS. AION é nome provisório.

## Ponto de retomada

- Entregue na documentação — plano em 34 módulos, pesquisa organizada em nove notas e matriz inicial com 50 referências. [Índice](README.md).
- Aprovado — pesquisa comparativa antes da gramática v0 e orquestrador opcional com nove papéis selecionados por tarefa no M5. [Decisões e tarefas](CONTROLE.md).
- Em aberto — tipagem, memória, efeitos, concorrência, nome definitivo e licença.
- D08 autoriza o primeiro incremento. [CLI experimental](../README.md) em Rust 1.90.0, comandos `new` e `check --json` apenas sintático. Onze testes e contratos passaram em Windows e Ubuntu 24.04.5. [Registro 7](HISTORICO.md) contém os comandos. Git local sem commit. Não há geração de executáveis AION nem destinos certificados.
- P02–P04 concluídas. [50 fichas](design/FEATURE_COMPARISON_MATRIX.md) e [23 ferramentas em sete grupos](design/TOOL_COMPARISON.md) com validação documental. Experimentos e benchmarks pendentes.
- **P05 concluída** — [12 decisões](design/V0_DECISIONS.md), [sintaxe 0.1](../docs/language/spec.md) delimitada e três testes novos. Nenhuma tarefa ativa.
- **E01 local concluída** — preservar .local-tools/wsl-aion, que contém o disco registrado de AION-Ubuntu-24.04. CI remota de M0 pendente. Sem remoto configurado. Solicitar destino e autorização antes de enviar. Após M0, iniciar resolução de nomes em M1.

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
