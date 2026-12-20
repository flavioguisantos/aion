# Efeitos e capacidades

[Índice](../README.md) · [Controle](../CONTROLE.md) · M3 · Parcial

Declarações de efeitos verificadas por chamada. Permissões e execução ainda pendentes. [Regras implementadas](../../docs/language/spec.md).

Comparar inferência inspirada em Koka com anotações explícitas em APIs públicas. Diferenciar efeito possível da função, recurso oferecido pelo destino, permissão declarada pelo produto e autorização efetiva do ambiente.

```text
fn calcular(a: i32, b: i32) -> i32 {
    return a + b;
}

fn carregar() -> Result<Data, Error> effects [network] {
    return http.get("/dados");
}
```

A notação é experimental. Uma função que chama `carregar` herda o requisito de rede, mesmo que a chamada seja indireta. Uma permissão de rede não implica acesso a todos os hosts.

| Verificação | Falha esperada |
|---|---|
| Função pura chama operação externa | Diagnóstico com cadeia de chamadas |
| Destino sem capacidade obrigatória | Incompatibilidade no planejamento |
| Dependência requer acesso ausente no manifesto | Negação sem ampliar permissões |
| Sistema operacional ou usuário revoga acesso | Erro tratável em execução |
| FFI sem contrato de efeitos | Recusar no subconjunto seguro |

Cobrir arquivos, rede, ambiente, processos, relógio e aleatoriedade. Definir tratamento de callbacks e efeitos genéricos antes de permitir inferência intermodular. Testar dependências transitivas e caminhos alternativos. A verificação estática precisa ser complementada pelos controles reais do ambiente. Ver [manifesto](../plano/20_PROJETO.md) e ADR-0005.
