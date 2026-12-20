# 16. Definição de pronto do primeiro incremento

[Índice](../README.md) · [Memória](../MEMORIA.md) · Verificado em Windows x86_64 e Ubuntu 24.04.5 x86_64 no WSL 2 ([registro 7](../HISTORICO.md)). CI remota pendente.

- [x] `cargo build --workspace` funciona.
- [x] `cargo test --workspace` passa.
- [x] `cargo fmt --all -- --check` passa.
- [x] `cargo clippy --workspace --all-targets -- -D warnings` passa.
- [x] `aion new hello --template cli` gera manifesto e `src/main.aion` sem sobrescrever arquivos. Omitir o template seleciona `cli`.
- [x] `aion check hello/src/main.aion --json` valida o exemplo da seção 31. Testar arquivo válido, erro léxico, erro sintático, arquivo ausente e destino de criação ocupado.
- [x] Testes de contrato validam schema, localização, códigos de saída e repetibilidade. Validar também o manifesto gerado.
- [x] Documentação descreve exatamente o que funciona e o que ainda não funciona.
- [x] Nenhum build ou relatório afirma garantias de segurança não verificadas.

---

**Nota final:** este documento é o plano inicial de engenharia, não uma promessa de que todas as plataformas serão suportadas no MVP. A abordagem correta é construir um compilador pequeno e verificável, provar uma vertical slice e ampliar a superfície gradualmente.
