# 27. MCP e agentes integrados: contrato técnico

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

## 27.1 MCP como adaptador

E21 implementa o [recorte de leitura por stdio](../../docs/adr/0006-mcp-boundary.md), com suporte às revisões 2025-11-25 e 2026-07-28 e limites de tamanho e frequência.

E22 acrescenta `project.inspect` sem argumentos. `aion mcp serve --transport stdio --workspace <diretório-absoluto>` autoriza a leitura de `aion.toml` na inicialização. A ferramenta retorna um retrato do manifesto por sessão e resume o layout declarado. O operador reinicia o processo para atualizar o retrato. A [ADR-0006](../../docs/adr/0006-mcp-boundary.md) define a superfície e os limites de acesso.

A E31 acrescenta `workflow.report` sem argumentos. `aion mcp serve --transport stdio --workflow <diretório-absoluto>` autoriza a leitura de `workflow.json` na inicialização. A ferramenta devolve o mesmo relatório da CLI para o estado capturado. O cliente consulta esse resultado em memória. [Limites do adaptador](../../docs/adr/0006-mcp-boundary.md)

A E32 verifica descoberta, catálogos e relatórios com o SDK Python oficial do MCP nas duas revisões stdio. Na revisão 2026-07-28, as respostas de `server/discover` e `tools/list` declaram cache privado com validade zero. A prova usa [dependências fixadas por hash](../../tests/mcp-sdk-requirements.txt) em Ubuntu isolado.

- Core engine sem LLM; CLI, SDK e MCP usam os mesmos serviços.
- Transporte MCP stdio primeiro; HTTP remoto apenas com autenticação, autorização, rate limit, isolamento e auditoria.
- Tools propostas: `project.create`, `project.inspect`, `language.spec`, `requirements.validate`, `target.list`, `target.inspect`, `package.search`, `package.add`, `compiler.check`, `compiler.build`, `test.run`, `security.audit`, `artifact.package`, `release.report`.
- Tools com schema JSON estrito, limites de tamanho/tempo, idempotência quando possível e logs sem segredos.
- Distinguir leitura, escrita local, execução sandboxed e ações externas irreversíveis.
- Nunca expor shell arbitrário, tokens ou deploy como ferramenta sem controle explícito.

## 27.2 Seleção dinâmica dos nove agentes

A E23 implementa a seleção por escopo declarado com `aion workflow plan`. A CLI emite os nove pareceres de seleção, as dependências, entregas e gates em JSON. [Contrato E23](../../docs/adr/0034-workflow-plan.md)

A E24 acrescenta estado local persistente e histórico de transições manuais por papel. O fluxo começa com o plano da E23 e exige que as dependências tenham passado antes de iniciar um papel. [Contrato E24](../../docs/adr/0035-workflow-state.md)

A E25 exige uma referência local para cada gate ao marcar um papel como `passed`. A CLI valida a cobertura dos gates e preserva o histórico anterior. O operador revisa as evidências e as aprovações de ações externas permanecem fora desse fluxo. [Contrato E25](../../docs/adr/0036-workflow-evidence.md)

A E26 acrescenta `aion workflow retry` para reabrir manualmente um papel após falha. Cada papel tem até três tentativas, incluindo a inicial. Retomar um papel bloqueado continua a tentativa atual. A CLI registra cada reabertura e reconstrói os contadores a partir do histórico. [Contrato E26](../../docs/adr/0037-workflow-retry.md)

A E27 acrescenta `aion workflow pause` e `aion workflow resume` para controlar o fluxo inteiro. A pausa persiste no histórico e suspende transições e novas tentativas dos papéis até a retomada. O estado e o contador de cada papel são preservados. [Contrato E27](../../docs/adr/0038-workflow-pause.md)

A E28 acrescenta `aion workflow cancel` para encerrar manualmente um fluxo ativo ou pausado. O cancelamento fica registrado no histórico, preserva os papéis e encerra as gravações do fluxo. A consulta por `status` continua disponível. [Contrato E28](../../docs/adr/0039-workflow-cancel.md)

A E29 acrescenta `--artifact` na transição para `passed`. O operador pode associar uma referência opcional a cada entrega planejada do papel. A CLI guarda as referências no mesmo evento que as evidências obrigatórias dos gates e trata os identificadores como dados locais. [Contrato E29](../../docs/adr/0040-workflow-artifacts.md)

A E30 acrescenta `aion workflow report` para consultar o estado do fluxo e, por papel, o resultado, as tentativas, as evidências dos gates e as referências das entregas. O relatório é derivado do histórico validado e a consulta preserva o arquivo de estado. [Contrato E30](../../docs/adr/0041-workflow-report.md)

A E33 integra seleção, recuperação e auditoria na [demonstração manual com `hello-api`](../../README.md#run-the-manual-workflow-with-hello-api). O cenário base percorre cinco papéis e recupera uma falha real da sonda HTTP na segunda tentativa do desenvolvedor. O cenário ampliado verifica a seleção dos nove papéis. A CLI e o MCP consultam o mesmo relatório e o fluxo opera com permissões vazias.

A E34 propõe o [contrato de execução isolada por papel](../../docs/adr/0042-workflow-execution.md). Cada tentativa exigirá autorização explícita e limites para a árvore inteira de processos. A execução será recusada se faltar algum controle. O primeiro cenário prevê um programa fixo de teste, sem rede, modelo ou acesso ao projeto. O resultado do processo não aprova gates. A CLI continua com acompanhamento manual e o MCP permanece somente para leitura.

A E35 implementa o validador interno de admissão em memória. A checagem usa estado, autorização, limites, controles e tempo fornecidos. A emissão e o consumo da autorização e a verificação dos controles do ambiente cabem ao futuro supervisor.

A E36 propõe a [reserva e recuperação da tentativa](../../docs/adr/0043-workflow-reservation.md). O supervisor deverá registrar em uma só transação o consumo da autorização, a tentativa, a revisão, a ocupação do fluxo e do supervisor e a auditoria. Uma interrupção não autoriza relançamento. Até confirmar a limpeza, o supervisor mantém novas execuções bloqueadas. O contrato preserva o fluxo manual e não amplia o acesso do MCP.

A E37 exercita a [reserva e a recuperação em memória](../../docs/adr/0043-workflow-reservation.md#executable-model-e37) com gerações, relógio e resultados de gravação sintéticos. A prova do armazenamento e dos controles reais fica para incrementos próprios.

A E38 especifica o [protocolo de prova do armazenamento do supervisor](../../docs/adr/0044-supervisor-storage-proof.md), com disputa entre escritores, interrupções durante o commit e critérios para aceitar a geração recuperada.

Antes de executar, mapear requisitos, produtos, destinos, arquivos afetados e riscos aos papéis da seção 8. Registrar no fluxo os papéis selecionados e dispensados, motivos, dependências, entregas, permissões e orçamento. Reavaliar a seleção ao mudar o escopo. Enviar a cada agente apenas os artefatos necessários.

- Acionar **Designer UX/UI** ao criar ou alterar telas, navegação, interações ou acessibilidade. Entregar os fluxos ao Desenvolvedor e os cenários ao QA.
- Acionar **Especialista em Banco de Dados** quando houver persistência, consultas ou migrações afetadas. Alinhar contratos com o Arquiteto e fornecer testes de integridade ao QA.
- Acionar **DevOps** para mudanças de infraestrutura, pipelines, containers ou configuração de implantação. Entregar evidências a Security & Release. A seleção não concede autorização de deploy.
- Acionar **Documentador** para mudanças de APIs públicas, comandos, instalação ou comportamento documentado. Validar exemplos antes da entrega.

Construir um grafo de tarefas com responsáveis e critérios de conclusão. Uma correção interna no parser pode dispensar os quatro especialistas. Uma aplicação com telas, banco de dados, pipeline e documentação pública pode envolver todos os nove. A seleção preserva revisões independentes, verificações obrigatórias e aprovações humanas.

Estados: `PENDING -> RUNNING -> BLOCKED | FAILED | PASSED`; persistir entradas, saídas, artefatos, versão do modelo, tool calls, hashes, decisões e aprovações. Gate de cada fase com checklist verificável. Reabrir fase responsável após falha, limitar tentativas e custos, preservar trilha de auditoria. Modos `express`, `standard`, `critical` alteram profundidade e aprovações, **nunca** pulam verificações mínimas de segurança. O usuário pode pausar, cancelar e retomar.

## 27.3 Resposta estruturada para agentes
```json
{
  "schema_version": "1.0",
  "task_id": "task-001",
  "status": "failed",
  "phase": "compiler.check",
  "diagnostics": [
    {
      "code": "E0104", "severity": "error", "file": "src/main.aion",
      "range": {"start": {"line": 12, "column": 7}, "end": {"line": 12, "column": 11}},
      "message": "Type mismatch", "cause": "Expected i32, found Bool",
      "spec": "types/assignment", "related": [], "suggestions": []
    }
  ],
  "artifacts": [],
  "retryable": true,
  "human_approval_required": false
}
```
Mensagens geradas por bibliotecas e código de terceiros são dados não confiáveis; não devem alterar políticas de agentes nem instruções do sistema.
