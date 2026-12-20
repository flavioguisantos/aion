# 31. Primeira sequência de trabalho

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

**M0.1** integra o M0. Antes de fechar a gramática v0, concluir a [pesquisa comparativa](../design/LANGUAGE_RESEARCH.md) e registrar as escolhas em [controle](../CONTROLE.md). A pesquisa pode ocorrer durante o planejamento.

Executar após aprovação, sem compromisso de prazo. Manter o estado em `AION/MEMORIA.md`, as tarefas em `AION/CONTROLE.md` e as decisões técnicas em `docs/adr/` quando o repositório for criado. Preservar o `AGENTS.md` existente.

| Tarefa | Arquivos principais | Aceite e risco controlado |
|---|---|---|
| 1. Inventariar ambiente e ferramentas | `README.md`, `docs/targets/compatibility.md` | Distinguir ferramentas disponíveis, ausentes e não verificadas. Preservar arquivos existentes |
| 2. Delimitar linguagem e arquitetura | `docs/adr/`, `docs/architecture/`, `docs/language/spec.md` | ADRs 0001–0009 com alternativas e estado, EBNF e dois exemplos. Registrar modelo de memória antes da execução |
| 3. Definir segurança e governança | `SECURITY.md`, `CONTRIBUTING.md`, `docs/security/` | Modelo de ameaças para compilador, pacotes e execução. Licença pendente até decisão do mantenedor |
| 4. Criar workspace e CI | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.github/workflows/` | Build e verificações da seção 16 em ambiente isolado. Distinguir resultados locais de CI remota |
| 5. Fixar contratos | `schemas/`, `tests/conformance/` | Validar exemplos positivos e negativos de manifesto, target e diagnósticos. Registrar versão e convenção de posições |
| 6. Implementar criação de projeto | `crates/aion-cli/`, `templates/cli/` | Criar exemplo em diretório temporário e recusar sobrescrita. Encerrar M0 somente com seus critérios satisfeitos |
| 7. Analisar sintaxe | `crates/aion-lexer/`, `crates/aion-parser/`, `crates/aion-ast/` | Testar UTF-8, comentários, tokens inválidos, fim inesperado, spans, recuperação e limites de profundidade |
| 8. Integrar verificação | `crates/aion-diagnostics/`, `tests/compile-pass/`, `tests/compile-fail/` | Verificar `new → check`, JSON determinístico, erros e documentação. Informar que M1 continua parcial |

**Programa de referência do primeiro incremento**

```text
module hello;

pub fn main() -> i32 {
    let value = 42;
    return value;
}
```

Aceitar inicialmente declaração de módulo, função pública sem parâmetros, retorno `i32`, variável local imutável, literais inteiros decimais, identificadores e `return`. Definir comentários, espaços, finais de linha e limites numéricos na EBNF. Remover o ponto e vírgula de `let` deve produzir erro localizado. A primeira entrega informa explicitamente o escopo sintático da checagem no JSON e na ajuda. Reservar a validação semântica completa do subconjunto para o restante de M1.
