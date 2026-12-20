# M0.1 — Pesquisa comparativa e design da linguagem

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

**Pergunta central** — Quais recursos permitem escrever e verificar um domínio portátil em AION com menos ambiguidade, preservando segurança e diagnósticos úteis?

## Procedimento

1. Fazer triagem das [50 referências](FEATURE_COMPARISON_MATRIX.md) por problema. Começar por Ruby, Crystal, Rust, Roc, Koka, Elm, F#, Chapel, Eiffel e Ballerina. Distinguir recurso de linguagem, biblioteca e ferramenta.
2. Para cada ID, registrar fonte primária, versão ou data de acesso, mecanismo, limitação, alternativa e impacto. Associar a fonte ao recurso exato. Identificar lacunas e divergências entre versões.
3. Comparar alternativas com o mesmo caso e entradas. Usar o pedido de [§17.5](../plano/17_TARGETS.md), arquivo que falha durante a leitura, cliente sem rede e formulário com erro de validação. Separar observações documentais de medições.
4. Avaliar com os [sete critérios](LANGUAGE_DESIGN_PRINCIPLES.md). Dar destino a cada recurso. Registrar impacto na gramática, memória, portabilidade, diagnósticos e compatibilidade. Manter experimentos posteriores fora da gramática v0.
5. Antes de congelar v0, resolver escolhas que afetam a primeira gramática. Para experimentos que exigem código, registrar protocolo e marco apropriado. A pesquisa documental não autoriza executar código.

## Síntese de P03

| Caso comum | Hipótese para avaliação | Evidência |
|---|---|---|
| Leitura interrompida | Combinar escopo de recurso e empréstimo local para impedir fechamento prematuro | [Ruby](evidencias/L25.md), [Rust](evidencias/L01.md) |
| Cliente sem rede | Isolar adaptador e rastrear efeitos indiretos, preservando o cálculo local | [Roc](evidencias/L26.md), [Koka](evidencias/L27.md) |
| Formulário inválido | Reutilizar transições de estado e separar erro de entrada de falha interna | [Elm](evidencias/L28.md), [Eiffel](evidencias/L36.md) |
| Pedido de 3 × 125 centavos | Preservar moeda no transporte, manter ordem da soma e recalcular no servidor | [F#](evidencias/L29.md), [Chapel](evidencias/L35.md), [Ballerina](evidencias/L43.md) |

Nenhuma proposta depende de ampliar agora a gramática experimental. P05 avaliará as alternativas após a triagem restante.

## Síntese de P04

As [50 fichas](FEATURE_COMPARISON_MATRIX.md) registram intenções preliminares para recursos individuais. São 20 para adaptar, 22 para experimentar, sete para adiar e uma para adotar (L50, WebAssembly como prova de portabilidade). A [comparação dos sete grupos](TOOL_COMPARISON.md) cobre 23 referências adicionais de ecossistema. Nenhuma contagem indica suporte implementado ou desempenho medido.

### Consolidação de propostas sobrepostas

| Decisão única para P05 | Evidências complementares | Onde avaliar primeiro |
|---|---|---|
| Legibilidade e forma canônica | L03, L25, L31, L32 | Convenções e formatação. Comparar uma forma de bloco e uma de mutabilidade |
| Ausência, falha e cobertura | L04, L06, L15, L23 | Um mecanismo de variantes com tipos distintos para ausência e erro |
| Posse, alocação e ABI | L01, L08, L16, L20, L22, L33 | Regras de transferência no núcleo e alocador por perfil. FFI com contrato próprio |
| Efeitos, execução e isolamento | L02, L05, L12, L13, L14, L27, T05 | Efeitos em tipos, cancelamento no runtime, supervisão na biblioteca e permissões no host |
| Constantes e expansão | L09, L30, L34, L39 | Um orçamento de avaliação. Separar interpretar IR de transformar sintaxe |
| Estado e interface | L07, L17, L28, L38, T03, T04 | Um modelo de mensagens e adaptadores por plataforma. Medir atualização e memória |
| Consultas e transporte | L10, L19, L42, L43, T01, T02, T06 | Contratos compartilhados, execução explícita e validação nas fronteiras |
| Contratos e provas | L21, L29, L36, L41, L47, T07 | Separar validação de entrada, teste, prova e obrigação pendente |
| Configuração e portabilidade | L26, L44, L45, L48, L50 | Um manifesto validado seleciona adaptadores sem executar código arbitrário |

L11 trata da observabilidade transversal. Os sete adiamentos têm condições de retorno nas fichas. L18 e L24 dependem de cargas mensuráveis e infraestrutura, L35 de semântica de redução, L37 de inspeção autorizada, L40 de genéricos estáveis, L46 de ABI e propriedade, L49 de hardware e orçamento reais.

**Resultado de P05** — A [revisão das nove notas](V0_DECISIONS.md) aplica os sete critérios e delimita a sintaxe 0.1. As fontes de versões diferentes descrevem mecanismos de referência, sem garantir compatibilidade entre versões.

## Ficha de evidência

Copiar por ID em `evidencias/LNN.md` nesta pasta quando houver pesquisa. Incluir pergunta, fonte e versão, trecho ou seção de referência, síntese própria, contraexemplo, alternativa AION, classificação justificada, teste proposto ou executado, limitações e decisão relacionada. Usar links relativos na matriz para fichas concluídas.

## Leituras iniciais discutidas

- Ruby — [blocos e argumentos](https://docs.ruby-lang.org/en/master/syntax/methods_rdoc.html), [coleções preguiçosas](https://docs.ruby-lang.org/en/3.1/Enumerator/Lazy.html) e [recursos em blocos](https://docs.ruby-lang.org/en/master/Kernel.html).
- [Roc e plataformas](https://www.roc-lang.org/docs/stable/langref/platforms/), [Koka e efeitos](https://koka-lang.github.io/), [Elm e estado](https://guide.elm-lang.org/architecture/buttons), [F# e unidades](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/units-of-measure) e [ReScript e representação](https://www.rescript-lang.org/syntax-lookup/decorator_unboxed/).

Esses links vieram da conversa. Revisar versões e escopo antes de usá-los como evidência definitiva.

## Benchmarking

Fixar fonte, compilador, opções, hardware, carga, aquecimento e número de repetições. Separar tempos de build limpo, incremental e execução. Registrar distribuição de latência, memória de pico, tamanho do artefato e dispersão. Comparar programas equivalentes com os mesmos testes e tratamento de erros. Para ergonomia, registrar erros de implementação, qualidade do diagnóstico, tempo de correção e tokens com o mesmo modelo e contexto. Publicar resultados negativos e dados brutos sem segredos. Não extrapolar de um programa para toda a linguagem.

**Aceite documental** — Triagem rastreável dos 50 IDs e grupos de ferramentas, justificativas e fontes para escolhas de v0, riscos adiados vinculados a marcos e revisão das nove notas de design. Resultados experimentais ficam pendentes até medição.
