# 18. Arquitetura interna de compilação

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Pipeline obrigatório:

```text
.aion source + aion.toml + aion.lock
  -> lexer -> parser -> AST com source spans
  -> resolução de nomes/módulos -> HIR
  -> verificação de tipos, traits e generics -> HIR tipada
  -> ownership/borrowing + análise de lifetime
  -> efeitos/capabilities + contratos
  -> MIR / IR tipada independente de plataforma
  -> otimização sem violar semântica
  -> LLVM IR / Wasm backend / outros backends versionados
  -> link + recursos/SDK adaptadores
  -> testes/gates de release
  -> pacote nativo / OCI / web / mobile
```

Regras de engenharia:
1. AST/HIR/MIR possuem schemas internos versionados e testes snapshot; não expor IR instável como ABI pública.
2. Erros recuperáveis com códigos estáveis, localização, explicação, sugestões e saída JSON; não corrigir código automaticamente sem diff auditável.
3. Frontend independente de LLVM; primeiro protótipo pode usar interpretador de IR ou backend simples, desde que explicitamente marcado experimental.
4. Backends implementam conformance tests compartilhados: tipos, overflow, panic, alocação, ABI, concorrência e tratamento de erros.
5. Determinismo: entradas, versões, flags e dependências idênticas devem produzir saídas reproduzíveis dentro do escopo documentado.
6. Otimizações devem preservar semântica, inclusive efeitos e garantias de memória; usar differential testing.
7. Evitar implementar ownership/borrow checker completo sem especificação formal incremental. Não usar Rust como prova automática de segurança do código AION.
8. Definir regras para `unsafe`, FFI, bibliotecas nativas, ponteiros, ABI e limites de confiança.

## 18.1 Semântica e segurança

- Tipagem estática; inferência local controlada; nenhuma coerção implícita perigosa.
- Erros como valores (`Result`/`Option` ou equivalentes), sem exceções ocultas no núcleo.
- Inteiros com comportamento de overflow documentado por perfil; nunca depender de comportamento indefinido.
- Concorrência: isolamento de dados, transferência explícita e verificação de races dentro do modelo suportado.
- IO por capabilities declaradas (`net`, `fs`, `env`, `process`, `clock`, `random`); o manifesto declara intenção e o runtime/OS deve impor isolamento real.
- FFI e `unsafe` são fronteiras explícitas, auditáveis e com política de publicação separada.
- Sem reflection arbitrária, macros Turing-completas ou execução de código em build scripts por padrão no MVP.
- Contratos de pré/pós-condição: definir quais são checados estaticamente, dinamicamente ou apenas por testes. Não anunciar prova formal quando há somente execução de testes.

## 18.2 Semântica comum e interoperabilidade

- Antes de M2, fixar em especificação e testes larguras de inteiros, divisão, resto, deslocamentos, ordem de avaliação, inicialização, igualdade e tratamento de erros. Propor overflow detectado em todos os perfis. Testar também builds otimizados.
- Especificar UTF-8, índices de texto, normalização e conversão entre strings nativas. Antes de habilitar ponto flutuante, decidir regras de arredondamento, NaN e precisão. Proibir otimizações que mudem resultados observáveis fora do contrato.
- Separar representação em memória do formato de intercâmbio. Definir serialização versionada, limites, campos opcionais, compatibilidade e tratamento de números fora da precisão do consumidor. Testar ida e volta entre servidor e clientes.
- Para cada ponte externa documentar quem aloca e libera buffers, validade de referências, erros, callbacks, cancelamento e afinidade de thread. Impedir que falhas atravessem a ABI sem conversão. Gerar bindings a partir de contratos e testar versões incompatíveis.
- Definir desligamento, suspensão, retomada, cancelamento e liberação de recursos. Testar o loop de eventos do navegador, o ciclo de vida mobile e o encerramento de serviços independentemente. Tratar falhas de memória segundo o perfil e documentar onde a recuperação é impossível.
