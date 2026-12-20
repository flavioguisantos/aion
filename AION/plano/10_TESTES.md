# 10. Estratégia de testes e segurança

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Camadas obrigatórias progressivas:

1. Lexer/parser: golden tests, entradas inválidas, fuzzing.
2. Tipagem/ownership: compile-pass e compile-fail com códigos de erro esperados.
3. IR: invariantes, validação estrutural e testes diferenciais.
4. Codegen: smoke tests, testes por target e sanitizers quando disponíveis.
5. Standard library: unitários, integração, property-based, fuzz targets.
6. Packages: resolução determinística, lockfile, checksums, conflito de versões, permissões.
7. MCP: schema validation, path traversal, injection, timeout, permission boundaries.
8. Containers/K8s: non-root, probes, graceful shutdown, cgroups, scans e políticas.
9. Supply chain: SBOM, hashes, proveniência, assinaturas, revisão de dependências e licenças.
10. Benchmarks: latência p50/p95/p99, throughput, RSS, CPU, cold start, tamanho do binário/imagem; comparar sob cargas equivalentes com Go e Rust.

**Política:** toda PR executa formatação, lint, testes relevantes e checagens de segurança. Release executa suíte completa, builds por target, testes de integração e auditorias. Se algum gate falhar, **não emitir selo verified** nem publicar artefato. Vulnerabilidades sem correção exigem exceção explícita, documentada, com prazo e responsável; falhas críticas bloqueiam release por padrão.
