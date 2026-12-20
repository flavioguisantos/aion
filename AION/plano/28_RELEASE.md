# 28. Testes obrigatórios e gates de release

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

E07 implementa [candidatos experimentais](../../docs/adr/0021-release-gate.md) por destino no subconjunto escalar. A verificação local exige testes e dois builds idênticos. Auditoria, SBOM, assinatura, certificação e publicação permanecem pendentes.

**Distinguir `build`, `test` e `release`:** `check`/`build` rápidos para desenvolvimento; `release` somente após pipeline completo. Um build local não pode afirmar que todos os testes do sistema foram executados quando não foram.

Camadas:
1. Unitários do compilador, parser, type checker, ownership e efeitos.
2. Golden tests de diagnósticos, AST e IR.
3. Compile-pass / compile-fail para semântica e segurança.
4. Property-based e fuzzing de parser, package resolver, IR e interfaces externas.
5. Differential testing contra semântica de referência.
6. Integração de stdlib, TLS, HTTP, filesystem, DB e subprocessos.
7. Conformance por target, OS, CPU e versões de SDK.
8. E2E de CLI, MCP, agente, web, desktop, Android e iOS.
9. Testes de supply chain, pacotes maliciosos, sandbox escape e prompt injection.
10. Performance, memory leaks, stress, concorrência e regressões.
11. Auditoria SAST, SCA, SBOM, assinaturas e políticas de capabilities.
12. Verificação formal selecionada para componentes críticos, quando disponível.

O relatório registra versão da ferramenta, revisão das fontes, versões do SDK e runtime, produto, target, ABI, ambiente de execução, hash do artefato, testes, resultados e exceções aprovadas. Distinguir artefato compilado de artefato assinado. Registrar ambos os hashes e comparar builds reproduzíveis antes da assinatura quando ela introduzir variação.

## 28.1 Matriz de suporte e promoção

Manter `docs/targets/compatibility.md` por versão, produto, target e versão mínima de ambiente. Associar cada célula ao relatório e à data da última execução.

| Estado | Evidência mínima |
|---|---|
| Planejado | Contrato e escopo previstos |
| Compila | Build limpo e inspeção do formato e ABI |
| Experimental | Execução mínima no destino ou emulador identificado, com limitações |
| Validado | Conformidade, integração e testes negativos no ambiente declarado |
| Certificado | Validação na plataforma de destino, pacote instalado quando aplicável, auditoria e gates de release aprovados |

Emulador, simulador e dispositivo físico têm evidências separadas. A aprovação no simulador não certifica um aparelho. A certificação vale apenas para a combinação testada. Registrar regressões e suspender a certificação da nova versão se a evidência faltar. Não publicar para destinos sem certificação. O selo técnico não autoriza publicação.

## 28.2 Frequência e rastreabilidade

- Em PR, validar formatação, lint, testes unitários, contratos, segurança e destinos afetados. Alterações no núcleo exigem testes diferenciais em todos os backends habilitados.
- Periodicamente, testar a matriz ampliada, fuzzing, builds limpos, regressão de desempenho e compatibilidade com SDKs. Explicitar infraestrutura indisponível e testes ignorados.
- Em release, reconstruir em dois diretórios limpos, verificar hashes no escopo declarado, testar o pacote final em cada destino solicitado e vincular o relatório ao artefato exato. Falha, cancelamento ou etapa obrigatória ausente bloqueia a promoção.
