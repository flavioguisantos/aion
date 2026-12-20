# Propostas de sintaxe

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

A referência para o primeiro incremento é o [programa da seção 31](../plano/31_PRIMEIRO_INCREMENTO.md). Os trechos abaixo são esboços para comparação. Nenhum foi compilado.

## Ruby e Crystal — chamadas legíveis

```text
let cliente = Cliente.new(nome: "Ana", ativo: true);
let nomes = usuarios.filter { u => u.ativo }.map { u => u.nome };
file.open("dados.txt") { arquivo => arquivo.read() }
```

Comparar o bloco final com `usuarios.filter(u => u.ativo)`. Escolher uma forma canônica por operação. Verificar argumentos ausentes, repetidos e desconhecidos, captura de variáveis e fechamento em erro. Avaliar avaliação preguiçosa explícita e custo de materializar resultados.

## Rust, Kotlin e F# — tipos e erros

```text
model Usuario {
    id: UUID,
    nome: String,
    idade: Option<i32>
}

fn buscar(id: UUID) -> Result<Usuario, Error> {
    let usuario = db.usuarios.find(id)?;
    return Ok(usuario);
}
```

Comparar `Option<i32>` com `i32?`. Evitar confundir ausência, propagação de erro e nomes de predicados terminados em interrogação. Testar ainda o diagnóstico de `BRL + USD` sem conversão explícita. Um modelo de dados precisa justificar sintaxe própria frente a um registro comum.

## APIs, dados e testes

```text
routes {
    get "/usuarios/{id}" => Usuarios.buscar;
}

let ativos = db.usuarios.filter(u => u.ativo).take(100).collect();

describe "Cadastro" {
    test "rejeita email inválido" {
        expect(cadastrar("invalido")).is_error();
    }
}
```

Comparar a tabela de rotas com `@GET("/usuarios/{id}")`. Validar tipos de parâmetros, colisão de rotas, consulta parametrizada e erros antes da execução. Distinguir operações locais de E/S remota. Avaliar recursos declarativos em SDKs antes de alterar o parser.

## UI e concorrência

```text
component Contador {
    state valor = 0;
    view {
        Column {
            Text("Contador: {valor}")
            Button("Incrementar") { valor += 1; }
        }
    }
}

let dados = parallel {
    clientes: buscarClientes(),
    pedidos: buscarPedidos()
};
```

Comparar estado local com mensagens e função de atualização pura. Especificar captura, ordem de resultados, cancelamento e propagação de erros antes de admitir `parallel`. Avaliar cada exemplo com um caso válido, um inválido e o diagnóstico esperado.
