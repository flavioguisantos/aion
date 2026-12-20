# P05 · Decisões para a primeira gramática AION

2026-12-19 · Codex · [ADR-0002](../../docs/adr/0002-grammar-and-types.md) · [Especificação](../../docs/language/spec.md) · [Controle](../CONTROLE.md)

**Escopo fechado em M0.1** — A edição v0 começa com o subconjunto sintático 0.1 já reconhecido pela CLI. A EBNF da especificação é a referência única. A revisão documental não congela recursos futuros, ABI, runtime ou garantias de segurança. As alternativas abaixo usam os IDs da [matriz](FEATURE_COMPARISON_MATRIX.md) e dos [grupos de ferramentas](TOOL_COMPARISON.md).

## Avaliação pelos sete critérios

Cada linha cobre as sete perguntas dos [princípios](LANGUAGE_DESIGN_PRINCIPLES.md). O benefício e o custo são hipóteses qualitativas. Resultados experimentais exigem medições.

| Decisão e evidência | 1. Problema e alternativa | 2. Segurança | 3. Trabalho poupado | 4. Previsibilidade | 5. Portabilidade | 6. Custo ou risco | 7. Camada e destino |
|---|---|---|---|---|---|---|---|
| V01 · L03, L25, L31, L32 | Reatribuição acidental. Comparar var e let mut | Inicialização obrigatória e let imutável | Dispensa anotar imutabilidade | Uma forma por intenção | Mesma regra em todos os hosts | var colide com nomes existentes | Núcleo 0.1 apenas let. M1 avaliar var contextual |
| V02 · L04, L06, L15 | Campo ausente confundido com zero. Option ou T? | Exigir tratamento da ausência | Evita sentinelas por API | Uma representação de ausência | Codificar ausência em fronteiras | Variantes exigem cobertura e layout | Em M1 desenhar Option como tipo de biblioteca sobre variantes. Adiar T? |
| V03 · L23, L25, L36 | Falha de leitura confundida com lista vazia. Result ou exceções implícitas | Erro propagado ou tratado | Contrato visível na assinatura | Distinguir ausência de erro | Converter falhas nativas no adaptador | Cobertura de ramos e custo de propagação | Preferir Result na biblioteca. Avaliar propagação abreviada após cobertura em M1 |
| V04 · L04, L15, L31 | Inferência global desloca erro de retorno | Assinatura pública explícita | Inferência apenas de locais | Declaração anterior ao uso | i32 tem largura fixa | Tabela de símbolos por função | Sintaxe 0.1 mantém i32. Resolução e inferência em M1 |
| V05 · L01, L08, L20, L22, L33 | Alias após movimento. Comparar cópia, empréstimo e contagem de referências | Evitar escrita compartilhada | Escopo local reduz anotações | Transferência deve indicar origem e uso inválido | Isolar alocador e ABI por destino | Cópias e retenção requerem medição | M2 escalares copiáveis. M3 empréstimos via ADR-0003 |
| V06 · L02, L05, L12–L14, L27, T05 | E/S indireta e tarefas órfãs. Efeitos ou permissões globais | Verificar efeitos e autorização real separadamente | Reutilizar análise de chamadas | Exibir cadeia até o efeito | Adaptar ciclo de eventos ao host | Cancelamento cooperativo pode atrasar saída | M3 efeitos e M4 runtime. Adiar parallel |
| V07 · L09, L21, L29, L34, L35 | Soma fora da faixa. Verificação ou retorno modular | Falha explícita antes de produzir total inválido | Mesma regra para constantes e execução | Preservar ordem e erro observável | Vetores comuns Linux e WASI | Checagens podem restringir otimização | 0.1 limita literais. M2 IR verificada. Moeda na biblioteca |
| V08 · L30, L39, T01, T07 | Expansão arbitrária de macros ou geração delimitada | Sem código de terceiros na análise | Geradores de SDK reutilizáveis | Mapear falhas à origem | Nenhum acesso implícito ao host | Quotas e mapas de origem | Evitar novas palavras para rotas e testes. SDK após M3 |
| V09 · L07, L17, L28, L38, T03–T04 | Estado duplicado entre telas ou atualização pura | Revalidar dados no servidor | Uma transição de estado compartilhada | Mensagens reproduzíveis | Adaptadores locais de UI | Memória das versões de estado | M6–M10 SDK. Adiar component e state |
| V10 · L10, L19, L42, L43, T02, T06 | Confundir consulta local e remota. Avaliação explícita ou implícita | Validar entradas e vincular valores | Gerar cliente e contrato juntos | Operação remota identificável | Conversão na fronteira | Serialização e validação | M4–M6 SDK de dados e HTTP |
| V11 · L16, L26, L44, L45, L48, L50 | Dependência do host. Escolha explícita ou descoberta implícita | Recusar adaptador ambíguo | Um domínio para cada produto | Manifesto determina entrada e alvo | M2 compara Linux e WASI | Infraestrutura por ABI | Toolchain e manifesto. Sem condicionais de plataforma no núcleo |
| V12 · L11, L36, L41, L47, T07 | Confundir teste com prova. Evidência separada por método | Pendência impede selo indevido | Relatório por artefato | Informar qual etapa foi verificada | Certificar cada destino | Auditoria e rastreio adicionais | CLI 0.1 indica syntax. M3 relatórios e provas seletivas |

## Conflitos resolvidos e limites

- **Nomes existentes** — Hoje `let var = 1;` é válido. Não reservar globalmente `var` numa atualização compatível. Se M1 incluir declaração mutável, distinguir a posição de início da declaração. Rejeitar a segunda grafia equivalente na mesma edição.
- **Ausência e erro** — Um pedido inexistente e uma leitura interrompida têm causas distintas. A proposta futura `Result<Option<Pedido>, Erro>` separa ambos. Adiar o sufixo `?` evita conflito entre tipo opcional, propagação de falha e nome de predicado. A CLI atual não aceita essa expressão de tipo.
- **Valores negativos** — O tipo assinado i32 não introduz operador unário automaticamente. Em 0.1, `-1` falha no sinal. Antes de acrescentar menos unário, especificar como representar o mínimo de i32. A entrada externa negativa do carrinho será tratada no domínio.
- **Sintaxe e semântica** — `return desconhecido;` e nomes duplicados são sintaticamente válidos. O próximo analisador deve resolver o inicializador antes de introduzir o nome, rejeitar leitura antes da declaração e duplicação no mesmo escopo e apontar a primeira declaração. Não alterar o significado de `scope: syntax` em resultados antigos.
- **Exemplos anteriores** — Blocos finais, chamadas nomeadas, expressões, contratos, UI e efeitos das notas exploratórias seguem fora da EBNF. A CLI não executa um programa AION.

## Revisão das nove notas de M0.1

| Nota | Resultado e condição de retorno |
|---|---|
| [Pesquisa](LANGUAGE_RESEARCH.md) | 50 referências e sete grupos rastreados. Comparações quantitativas permanecem abertas |
| [Matriz](FEATURE_COMPARISON_MATRIX.md) | Intenções por recurso. Os sete adiamentos continuam condicionados aos critérios das fichas |
| [Princípios](LANGUAGE_DESIGN_PRINCIPLES.md) | Aplicados em V01–V12. Segurança e interpretação inequívoca são condições de entrada |
| [Sintaxe](SYNTAX_PROPOSALS.md) | V01–V04 e V08–V10 delimitam exemplos e conflitos da edição |
| [Memória](MEMORY_MODEL.md) | V05. Exigir testes de transferência e destruição antes de recursos com posse |
| [Concorrência](CONCURRENCY_MODEL.md) | V06. Definir cancelamento e pressão de retorno antes de tarefas concorrentes |
| [Efeitos](EFFECT_SYSTEM.md) | V06. Reavaliar callbacks e permissões transitivas antes de E/S |
| [Plataforma](PLATFORM_ABSTRACTION.md) | V11. Exigir a mesma saída de 375 centavos em Linux e WASI em M2 |
| [Evolução](LANGUAGE_EVOLUTION.md) | V12. Registrar incompatibilidades, migração, versão e evidência antes de alterar contratos |

## Critério de encerramento

P05 encerra a triagem documental. [Casos de conformidade](../../crates/aion-syntax/tests/v0.rs) preservam o limite atual. M0 ainda exige CI verde. A próxima mudança semântica deve manter testes independentes para a sintaxe e apresentar diagnósticos determinísticos de nomes ausentes e duplicados.
