# D13 — Seleção automática de subagentes do Codex

[Controle](CONTROLE.md) · [Memória](MEMORIA.md) · [Roteiro](plano/29_ROADMAP.md)

Vigente a partir de E18. O usuário autorizou a delegação automática para a tarefa solicitada, sem aprovação por tarefa ou troca de modelo. O modelo da conversa principal permanece o da sessão. Esta regra organiza o desenvolvimento da AION e independe do orquestrador previsto no M5.

## Execução

1. Ao receber uma tarefa, consultar memória e controle. Conferir modelos e níveis disponíveis na sessão. Antes de executar, registrar no controle e informar em uma linha o ID, o objetivo, o modelo com versão, o raciocínio e o motivo. Prosseguir imediatamente.
2. Delegar a execução ao subagente recomendado com modelo e esforço explícitos. Para selecionar outro modelo que o da sessão, usar `spawn_agent` com `fork_turns="none"`, `model` e `reasoning_effort`. Fornecer contexto mínimo autossuficiente, arquivos permitidos, restrições, critérios de aceite e testes. Solicitar evidências e limitações.
3. Usar um executor por padrão. Evitar duplicar trabalho. Reservar revisão adicional para riscos concretos. Se houver incerteza de arquitetura, falhas recorrentes ou risco novo, ajustar a escolha conforme a tabela e registrar o motivo. Se a opção estiver indisponível, escolher outra compatível. Se a delegação for inviável, a sessão principal executa e registra a limitação.
4. A sessão principal coordena, revisa o diff, verifica os testes e registra modelo e esforço solicitados, execução confirmada, desvios e resultados. Só ela encerra a tarefa, atualiza os registros centrais e cumpre D09, D12 e D10. Subagentes seguem o escopo recebido, sem redelegar ou repetir o encerramento.
5. Preservar as [autorizações para ações sensíveis](plano/00_REGRAS.md) e as instruções atuais do usuário. A escolha automática não autoriza gastos adicionais, instalação, publicação de imagens, deploy ou início autônomo da tarefa seguinte.

## Critérios para novas tarefas

| Trabalho predominante | Modelo | Esforço |
|---|---|---|
| Documentação e registros simples | gpt-6-luna | low |
| Alteração repetitiva com resultado verificável | gpt-6-luna | medium |
| Interface e validação visual | gpt-6.1-terra | medium |
| Implementação com contrato definido | gpt-6.2-sol | medium |
| Integração complexa entre ambientes | gpt-6.2-sol | high |
| Arquitetura, compilador ou revisão crítica | gpt-6.3-astra | high |
| Segurança, isolamento ou memória da linguagem | gpt-6.3-astra | xhigh |

Em cada nova linha do controle, incluir ID, objetivo, complexidade, criticidade, modelo, esforço, justificativa e estado. Usar os valores de esforço da tabela. Registrar a escolha real no histórico mesmo quando coincidir com a recomendação. Não presumir economia ou equivalência de qualidade sem medição.

## Tarefas abertas e planejamento

As linhas de M5 a M11 orientam a divisão futura dos [marcos](plano/29_ROADMAP.md). Reavaliar cada recorte antes de executá-lo.

| Escopo | Complexidade / criticidade | Modelo | Esforço | Motivo |
|---|---|---|---|---|
| E18 · índice OCI local amd64 e arm64 | Média / alta | gpt-6.2-sol | medium | Integrar duas imagens já testadas e validar os descritores |
| E19 · Kubernetes local | Alta / alta | gpt-6.2-sol | high | Integrar réplicas, sondas, limites e encerramento |
| E20 · métricas do servidor no kind | Alta / alta | gpt-6.2-sol | high | Integrar métricas de aplicação à prova de cluster |
| E21 · base MCP stdio | Alta / alta | gpt-6.3-astra | high | Definir contrato, ferramentas de leitura e limites do adaptador |
| E22 · inspeção de projeto por MCP | Alta / alta | gpt-6.3-astra | xhigh | Delimitar acesso ao sistema de arquivos e verificar isolamento |
| E23 · planejamento local de papéis | Alta / alta | gpt-6.3-astra | high | Definir a seleção e o grafo de dependências antes da execução |
| E24 · estado e transições do fluxo | Alta / alta | gpt-6.3-astra | high | Definir o contrato persistente e revisar dependências, concorrência e recuperação |
| E25 · referências de evidência dos gates | Alta / alta | gpt-6.3-astra | high | Validar a regra de aprovação e preservar o replay dos estados anteriores |
| M5 · MCP e nove agentes | Alta / alta | gpt-6.3-astra | high | Projetar contratos, seleção e recuperação |
| M6 · permissões WASI | Alta / alta | gpt-6.3-astra | xhigh | Garantir isolamento de capacidades |
| M6 · Wasm e DOM | Alta / alta | gpt-6.2-sol | high | Integrar navegador, eventos e API |
| M7 · servidor de desenvolvimento e HMR | Alta / média | gpt-6.2-sol | high | Coordenar compilação incremental e recuperação |
| M7 · interface web | Média / média | gpt-6.1-terra | medium | Validar estados visuais e interação |
| M8 · Linux, Windows e macOS | Alta / alta | gpt-6.2-sol | high | Verificar instalação e execução por plataforma |
| M9 · Android | Alta / alta | gpt-6.2-sol | high | Integrar JNI, empacotamento e ciclo de vida |
| M10 · iOS | Alta / alta | gpt-6.2-sol | high | Integrar Swift, simulador e dispositivo |
| M11 · registro e auditoria de distribuição | Alta / alta | gpt-6.3-astra | xhigh | Revisar integridade e cadeia de distribuição |
| M11 · SDKs e benchmarks | Alta / média | gpt-6.2-sol | high | Comparar produtos com evidências reproduzíveis |

## Primeira aplicação

**E18 · GPT-6.2 Sol · médio** — criar um índice OCI local para as imagens Linux amd64 e arm64 da E17. Verificar se cada plataforma aponta para o manifesto correto, conferir tamanhos e digests e testar entradas inconsistentes. Preservar as imagens individuais. Sem envio a registry.

Referência operacional dos [subagentes do Codex](https://learn.chatgpt.com/docs/agent-configuration/subagents).
