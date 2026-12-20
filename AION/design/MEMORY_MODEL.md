# Modelo de memória

[Índice](../README.md) · [Controle](../CONTROLE.md) · M3 · Parcial

Transferência de Resource, empréstimos por chamada e reatribuição verificados. Destruição ainda pendente. [Regras implementadas](../../docs/language/spec.md).

**Hipótese para ADR-0003** — Propriedade única, transferências explícitas na semântica, empréstimos de escopo limitado e inferência local. Avaliar cópia para valores escalares. Documentar quando cópia é permitida e o custo de clonagem. Comparar com contagem de referências e coleta automática quanto a ciclos, pausas, custo em Wasm e complexidade de uso.

## Contrato a especificar

- Definir o estado de cada valor após construção, movimento, empréstimo e destruição. Definir se caminhos de controle podem deixar uma variável parcialmente inicializada.
- Propor leitores compartilhados ou escritor exclusivo. Rejeitar referência que sobreviva ao proprietário. Delimitar empréstimos por escopo antes de inferências mais avançadas.
- Recursos adquiridos por bloco devem ser liberados uma vez ao concluir, retornar ou propagar erro. Definir política para falha na própria liberação e abortamento.
- FFI exige contrato de posse, validade de buffers, cópia e destruidor por ABI. Proibir ponteiros arbitrários no subconjunto inicial.

| Cenário | Resultado candidato |
|---|---|
| Ler escalar copiado | Aceitar |
| Ler recurso transferido | Rejeitar na segunda leitura e apontar a transferência |
| Alterar durante leitura ainda ativa | Rejeitar e indicar ambos os intervalos |
| Devolver referência a variável local | Rejeitar |
| Erro dentro de bloco de arquivo | Observar uma única liberação |

M2 restringe a execução a valores simples sem referências arbitrárias. M3 exige testes positivos e negativos do subconjunto antes de anunciar garantias. Usar [§18](../plano/18_COMPILADOR.md) para requisitos de interoperabilidade.
