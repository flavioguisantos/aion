# 7. MCP para Codex e outras IAs

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

A E21 implementa o [adaptador MCP por stdio](../../docs/adr/0006-mcp-boundary.md) e as ferramentas `language.spec`, `target.list` e `target.inspect`, sobre dados incorporados ao binário.

Ferramentas previstas:

| Tool | Finalidade | Permissão |
|---|---|---|
| `project.create` | scaffold com tipo e target | escrita no workspace autorizado |
| `project.inspect` | leitura de manifesto e árvore | leitura |
| `language.spec` | consultar gramática e contratos | leitura |
| `target.list` | enumerar alvos experimentais | leitura |
| `target.inspect` | consultar a descrição de um alvo experimental | leitura |
| `package.search` | buscar pacote local/registry confiável | leitura/rede autorizada |
| `package.add` | atualizar manifesto/lockfile | escrita + consentimento para dependências |
| `compiler.check` | checagem e diagnósticos JSON | execução isolada |
| `compiler.build` | compilação por target | execução isolada |
| `test.run` | testes em sandbox | execução isolada |
| `security.audit` | vulnerabilidades, licenças e capacidades | leitura/execução isolada |
| `artifact.package` | OCI/K8s com aprovação para publicar | escrita controlada |

**Controles:** path allowlist, validação de parâmetros, timeouts, quotas CPU/RAM, logs de auditoria, autenticação/autorização se exposto em rede, confirmação para ações sensíveis, nenhuma execução de shell arbitrário exposta via MCP. Implementar MCP como adaptador de serviços internos; CLI e MCP compartilham a mesma lógica.
