# 7. MCP para Codex e outras IAs

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

A E21 implementa o [adaptador MCP por stdio](../../docs/adr/0006-mcp-boundary.md) e as ferramentas `language.spec`, `target.list` e `target.inspect`, sobre dados incorporados ao binário.

A E22 inclui `project.inspect` quando o operador autoriza um diretório de projeto com `--workspace`. A ferramenta retorna metadados e o layout declarado em `aion.toml`, lido na inicialização. A listagem da árvore física permanece no planejamento.

A E31 inclui `workflow.report` quando o operador autoriza um diretório de fluxo com `--workflow`. O adaptador lê `workflow.json` na inicialização e expõe o [relatório validado](../../docs/adr/0041-workflow-report.md) em modo somente leitura.

Ferramentas previstas:

| Tool | Finalidade | Permissão |
|---|---|---|
| `project.create` | scaffold com tipo e target | escrita no workspace autorizado |
| `project.inspect` | inspeção do manifesto e do layout declarado na E22, listagem da árvore prevista | leitura no workspace autorizado |
| `language.spec` | consultar gramática e contratos | leitura |
| `target.list` | enumerar alvos experimentais | leitura |
| `target.inspect` | consultar a descrição de um alvo experimental | leitura |
| `workflow.report` | consultar o relatório de um fluxo capturado na inicialização | leitura no fluxo autorizado |
| `package.search` | buscar pacote local/registry confiável | leitura/rede autorizada |
| `package.add` | atualizar manifesto/lockfile | escrita + consentimento para dependências |
| `compiler.check` | checagem e diagnósticos JSON | execução isolada |
| `compiler.build` | compilação por target | execução isolada |
| `test.run` | testes em sandbox | execução isolada |
| `security.audit` | vulnerabilidades, licenças e capacidades | leitura/execução isolada |
| `artifact.package` | OCI/K8s com aprovação para publicar | escrita controlada |

**Controles:** path allowlist, validação de parâmetros, timeouts, quotas CPU/RAM, logs de auditoria, autenticação/autorização se exposto em rede, confirmação para ações sensíveis, nenhuma execução de shell arbitrário exposta via MCP. Implementar MCP como adaptador de serviços internos; CLI e MCP compartilham a mesma lógica.
