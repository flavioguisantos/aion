# 4. Design inicial da linguagem

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

**M0.1** — A [revisão P05](../design/V0_DECISIONS.md) delimitou o [subconjunto sintático vigente](../../docs/language/spec.md). Abaixo estão diretrizes para a evolução da linguagem. Apenas a EBNF vigente determina o que a CLI aceita.

## Regras sintáticas

- Arquivos `.aion` (provisório), módulos explícitos, imports explícitos, sem macros arbitrárias no MVP.
- `let` imutável por padrão; `var` para mutabilidade explícita.
- Tipos estáticos, inferência local limitada; funções públicas com assinatura completa.
- `Result<T, E>` e `Option<T>`; erros tratados explicitamente.
- Sem conversões implícitas perigosas; operações aritméticas com política definida para overflow.
- `unsafe` proibido no safe subset; FFI somente via boundary auditado em fases futuras.
- Modelo de memória: especificar ownership, move, referências, lifetimes e aliasing antes de implementar o borrow checker. **Não afirmar equivalência com Rust sem provas/testes.**
- Concorrência e async somente após definir modelo de memória e efeitos.
- Capacidades para rede, filesystem, subprocessos e relógio declaradas no manifesto; distinguir verificação estática de enforcement em sandbox/OS.

## Exemplo ilustrativo — **não é sintaxe final**

```text
module hello.api;

pub fn greet(name: String) -> String {
    return "Hello, " + name;
}

pub fn main() -> Result<Unit, Error> {
    let message = greet("world");
    print(message);
    return Ok(());
}
```

O Codex deve criar `docs/language/spec.md` com gramática EBNF, regras de tipagem, semântica operacional mínima, escopo, erros, ownership, efeitos e exemplos positivos/negativos. Mudanças semânticas exigem ADR e testes de conformidade.

## Diagnósticos para pessoas e agentes

Toda falha deve indicar código estável, severidade, mensagem, causa, sugestões e referência à especificação. Arquivo e intervalo podem ser nulos para erros sem fonte. Usar caminhos relativos ao projeto, linhas e colunas a partir de 1, colunas em valores escalares Unicode e fim exclusivo. Ordenar por caminho, posição e código. Não aplicar correções automaticamente. Exemplo:

```json
{
  "schema_version": "1.0",
  "diagnostics": [{
    "code": "E-MOVE-001",
    "severity": "error",
    "file": "src/main.aion",
    "range": {"start": {"line": 4, "column": 3}, "end": {"line": 4, "column": 12}},
    "message": "Value used after move",
    "cause": "Ownership was transferred earlier",
    "spec": "ownership/move",
    "related": [],
    "suggestions": [{"description": "Borrow the value instead of moving it"}]
  }]
}
```
