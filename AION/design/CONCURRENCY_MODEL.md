# Concorrência e ciclo de vida

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

**Objetivo** — Permitir trabalho concorrente com propriedade e término previsíveis. Depende do [modelo de memória](MEMORY_MODEL.md) e das [regras de efeitos](EFFECT_SYSTEM.md).

Comparar tarefas estruturadas, canais e atores supervisionados. Começar pelo menor modelo capaz de cancelar uma operação composta. Reservar distribuição e reinício automático para experimentos com operações idempotentes.

1. Uma tarefa pertence a um escopo. Ao sair, aguardar conclusão ou cancelar e liberar recursos. Definir prazos e tratamento de tarefas que não cooperam.
2. Transferir valores ou compartilhar dados imutáveis com validade suficiente. Especificar o que pode atravessar uma suspensão e uma fronteira de thread.
3. Definir limite de fila, pressão de retorno e comportamento de sobrecarga. Uma falha em tarefa filha deve ter destino observável.
4. Separar o contrato de execução dos mecanismos locais. Testar sinais em servidores, loop de eventos no navegador e suspensão ou retomada mobile.

**Cenário de aceite proposto** — Iniciar duas buscas. Falhar a primeira durante a espera da segunda. Observar erro, cancelamento, liberação e ausência de tarefas órfãs. Repetir com conclusão simultânea e fila cheia. Documentar ordem observável e política para falhas concorrentes. Antes de M4, exercitar encerramento com prazo e novas requisições bloqueadas.
