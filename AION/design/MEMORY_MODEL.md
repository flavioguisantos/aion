# Modelo de memória

[Índice](../README.md) · [Controle](../CONTROLE.md) · M3 · Subconjunto experimental

Transferência de Resource, empréstimos por chamada, reatribuição e destruição determinística validados no subconjunto do [ADR-0003](../../docs/adr/0003-memory.md). O host Rust fornece o recurso. O emissor de módulo único delega a liberação ao Rust e não expõe o conteúdo à AION.

Na saída, liberam-se os locais ainda possuídos na ordem inversa das declarações e depois os parâmetros restantes na ordem inversa da assinatura. O retorno transfere a posse ao chamador. A substituição bem-sucedida libera o valor anterior se ainda estiver ativo. O contrato exige destrutores sem falha. Abortamento, encerramento forçado, fechamento com erro, FFI e recursos entre pacotes ficam fora do aceite M3.

**Decisão M3** — Propriedade única, empréstimos limitados à chamada e cópia de i32 e bool. Sem clonagem implícita de Resource.

## Questões para ampliação do subconjunto

- Definir o estado de cada valor após construção, movimento, empréstimo e destruição. Definir se caminhos de controle podem deixar uma variável parcialmente inicializada.
- Propor leitores compartilhados ou escritor exclusivo. Rejeitar referência que sobreviva ao proprietário. Delimitar empréstimos por escopo antes de inferências mais avançadas.
- Recursos adquiridos por bloco devem ser liberados uma vez ao concluir, retornar ou propagar erro. Definir política para falha na própria liberação e abortamento.
- FFI exige contrato de posse, validade de buffers, cópia e destruidor por ABI. Proibir ponteiros arbitrários no subconjunto inicial.

| Cenário | Resultado observado |
|---|---|
| Ler escalar copiado | Aceitar |
| Ler recurso transferido | Rejeitar na segunda leitura e apontar a transferência |
| Alterar durante leitura ainda ativa | Rejeitar e indicar ambos os intervalos |
| Devolver referência a variável local | Rejeitar |
| Erro dentro de bloco de arquivo | Observar uma única liberação |

O [teste de execução](../../tests/resources/host.rs) observa a ordem de destruição no Linux e WASI e confirma o fechamento de arquivo somente no Linux. Usar [§18](../plano/18_COMPILADOR.md) para requisitos de interoperabilidade.
