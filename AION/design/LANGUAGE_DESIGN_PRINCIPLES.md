# Princípios de design

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

AION combina expressividade para pessoas, contratos legíveis por ferramentas e semântica independente de IA. Usar Rust como referência de segurança, Ruby e Crystal para ergonomia, Go para simplicidade e Roc para separação de plataforma.

## Local de cada recurso

| Camada | Responsabilidade |
|---|---|
| Núcleo | Tipos, funções, controle de fluxo, memória e regras de efeitos |
| Biblioteca padrão | Coleções, recursos, texto, rede e tarefas conforme perfil |
| SDKs | UI, HTTP, dados, integrações nativas e adaptadores |
| Toolchain | Análise, build, testes, pacotes e diagnósticos |
| Inteligência | MCP e nove papéis opcionais, sem dependência de IA no binário |

## Sete perguntas para cada decisão

1. Que problema reproduzível resolve?
2. Como preserva segurança, inclusive no erro?
3. Quanto trabalho de desenvolvimento elimina?
4. Uma pessoa e um agente conseguem prever o comportamento?
5. O que ocorre em cada ambiente relevante?
6. Qual o custo de compilação, execução e manutenção?
7. Pode ficar em biblioteca ou SDK sem ampliar a gramática?

Registrar resposta e contraexemplo. Segurança e semântica inequívoca são condições de entrada. Entre alternativas elegíveis, preferir menor complexidade e medir o benefício. Evitar múltiplas sintaxes equivalentes, coerções perigosas, reflexão irrestrita, exceções invisíveis e dependências externas obrigatórias.

**Exemplo** — Rotas declarativas podem ser oferecidas por um SDK HTTP. Só propor nova sintaxe se uma API tipada não representar o contrato com clareza e se diagnósticos preservarem a origem do erro.
