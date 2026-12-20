# Matriz de referências e hipóteses

[Índice](../README.md) · [Controle](../CONTROLE.md) · M0.1 · Proposta

As 50 entradas delimitam o universo inicial, incluindo linguagens, dialetos e a representação de execução WebAssembly. Cada linha é uma pergunta de pesquisa. A classificação é preliminar e se aplica ao recurso, sem aprovar toda a tecnologia. O [protocolo de pesquisa](LANGUAGE_RESEARCH.md) define as evidências necessárias.

| ID | Referência | Recurso a investigar | Intenção | Teste ou pergunta |
|---|---|---|---|---|
| L01 | [Rust](evidencias/L01.md) | Ownership e empréstimos | Adaptar | Rejeitar uso após transferência sem anotações desnecessárias |
| L02 | [Go](evidencias/L02.md) | Concorrência e builds simples | Adaptar | Cancelar tarefas filhas sem vazamentos |
| L03 | [Python](evidencias/L03.md) | Legibilidade | Adaptar | Medir ambiguidades em código curto |
| L04 | [TypeScript](evidencias/L04.md) | Uniões discriminadas | Experimentar | Exigir cobertura de casos |
| L05 | [JavaScript](evidencias/L05.md) | Eventos e assincronismo | Adaptar | Evitar bloqueio do navegador |
| L06 | [Kotlin](evidencias/L06.md) | Ausência de valor e modelos de dados | Adaptar | Evitar dois tipos equivalentes de ausência |
| L07 | [Swift](evidencias/L07.md) | Protocolos e UI declarativa | Experimentar | Compartilhar estado entre renderizadores |
| L08 | [C](evidencias/L08.md) | ABI e interoperabilidade | Adaptar | Testar layout e liberação de buffers |
| L09 | [C++](evidencias/L09.md) | Genéricos e avaliação estática | Experimentar | Medir tamanho de binário e custo de compilação |
| L10 | [C#](evidencias/L10.md) | Consultas integradas | Experimentar | Distinguir coleção local de consulta remota |
| L11 | [Java](evidencias/L11.md) | Ferramentas empresariais | Adaptar | Rastrear falhas entre serviços |
| L12 | [Elixir](evidencias/L12.md) | Supervisão | Experimentar | Limitar reinícios após falha |
| L13 | [Erlang](evidencias/L13.md) | Isolamento de processos | Experimentar | Conter falhas de um worker |
| L14 | [Haskell](evidencias/L14.md) | Pureza e tipos algébricos | Adaptar | Impedir E/S em domínio puro |
| L15 | [OCaml](evidencias/L15.md) | Inferência e casamento de padrões | Adaptar | Localizar erro de tipo na origem |
| L16 | [Zig](evidencias/L16.md) | Compilação cruzada e alocadores | Adaptar | Detectar sysroot ausente |
| L17 | [Dart](evidencias/L17.md) | Integração com UI multiplataforma | Experimentar | Distinguir linguagem e Flutter |
| L18 | [Julia](evidencias/L18.md) | Especialização numérica | Adiar | Medir custo e benefício em computação científica |
| L19 | [SQL](evidencias/L19.md) | Consultas declarativas | Adaptar | Gerar parâmetros e validar tipos |
| L20 | [Lua](evidencias/L20.md) | Integração leve | Experimentar | Medir footprint de um host mínimo |
| L21 | [Ada](evidencias/L21.md) | Subtipos e contratos | Adaptar | Rejeitar valores fora da faixa |
| L22 | [Pony](evidencias/L22.md) | Capacidades de referência | Experimentar | Impedir compartilhamento mutável indevido |
| L23 | [Gleam](evidencias/L23.md) | Erros explícitos | Adaptar | Exigir tratamento de resultados |
| L24 | [Mojo](evidencias/L24.md) | Aceleradores | Adiar | Definir comportamento sem GPU |
| L25 | [Ruby](evidencias/L25.md) | Blocos, argumentos nomeados e coleções | Adaptar | Fechar recursos em todos os caminhos de saída |
| L26 | [Roc](evidencias/L26.md) | Separação de plataforma | Adaptar | Executar domínio sem importar SDK |
| L27 | [Koka](evidencias/L27.md) | Efeitos tipados | Experimentar | Detectar acesso indireto à rede |
| L28 | [Elm](evidencias/L28.md) | Modelo, atualização e visualização | Adaptar | Reproduzir eventos sem depender de UI |
| L29 | [F#](evidencias/L29.md) | Unidades de medida | Experimentar | Recusar soma entre moedas distintas |
| L30 | [Nim](evidencias/L30.md) | Metaprogramação | Experimentar | Restringir expansão por tempo e memória |
| L31 | [Crystal](evidencias/L31.md) | Expressividade e tipos estáticos | Adaptar | Comparar inferência com assinaturas explícitas |
| L32 | [V](evidencias/L32.md) | Simplicidade | Experimentar | Contar formas equivalentes da mesma operação |
| L33 | [Odin](evidencias/L33.md) | Alocação explícita | Experimentar | Executar sem alocador global |
| L34 | [D](evidencias/L34.md) | Execução em compilação | Experimentar | Garantir determinismo sem acesso ao host |
| L35 | [Chapel](evidencias/L35.md) | Paralelismo de dados | Adiar | Comparar redução distribuída e sequencial |
| L36 | [Eiffel](evidencias/L36.md) | Pré e pós-condições | Adaptar | Localizar violações e distinguir prova de teste |
| L37 | [Smalltalk](evidencias/L37.md) | Desenvolvimento interativo | Adiar | Inspecionar valores sem expor segredos |
| L38 | [Clojure](evidencias/L38.md) | Coleções persistentes | Experimentar | Medir retenção de memória após atualizações |
| L39 | [Racket](evidencias/L39.md) | Linguagens de domínio | Experimentar | Preservar diagnósticos com localização original |
| L40 | [Idris](evidencias/L40.md) | Tipos dependentes | Adiar | Avaliar validação de tamanhos estáticos |
| L41 | [Lean](evidencias/L41.md) | Provas seletivas | Experimentar | Modelar uma invariante da IR |
| L42 | [ReScript](evidencias/L42.md) | Integração tipada com JS | Adaptar | Validar valor externo incompatível |
| L43 | [Ballerina](evidencias/L43.md) | Contratos de serviços | Adaptar | Gerar e testar cliente a partir do contrato |
| L44 | [Pkl](evidencias/L44.md) | Configuração tipada | Experimentar | Detectar chave desconhecida no manifesto |
| L45 | [Dhall](evidencias/L45.md) | Configuração restrita | Experimentar | Limitar avaliação de configuração |
| L46 | [Carbon](evidencias/L46.md) | Evolução e interoperabilidade | Adiar | Esboçar migração de uma API |
| L47 | [SPARK](evidencias/L47.md) | Verificação seletiva | Experimentar | Separar obrigações provadas e pendentes |
| L48 | [Scala](evidencias/L48.md) | Composição e tipos | Experimentar | Evitar resolução implícita ambígua |
| L49 | [Forth](evidencias/L49.md) | Núcleo mínimo | Adiar | Avaliar execução em dispositivo restrito |
| L50 | [WebAssembly](evidencias/L50.md) | Modelo de execução portátil | Adotar | Comparar saídas em WASI e Linux |

## Ferramentas e ecossistemas

| Área | Referências para comparar | Resultado a testar |
|---|---|---|
| [T01 · Aplicações](TOOL_COMPARISON.md) | Rails, Django, Laravel, Spring Boot | Criar serviço e migrar dados com poucas configurações explícitas |
| [T02 · APIs e eventos](TOOL_COMPARISON.md) | FastAPI, Phoenix, LiveView | Contratos, documentação e reconexão |
| [T03 · Web](TOOL_COMPARISON.md) | Svelte, React, SolidJS, Vite | Renderização, reatividade e recarga com recuperação de erros |
| [T04 · UI](TOOL_COMPARISON.md) | Flutter, Jetpack Compose, SwiftUI | Estado compartilhado, acessibilidade e integração local |
| [T05 · Toolchain](TOOL_COMPARISON.md) | Cargo, Bun, Deno | Experiência integrada, permissões e lockfile |
| [T06 · Dados e operação](TOOL_COMPARISON.md) | Prisma, Terraform, Nix | Consultas tipadas, planos de mudança e reprodutibilidade |
| [T07 · Qualidade e agentes](TOOL_COMPARISON.md) | RSpec, AI-DLC, MCP | Cenários legíveis, artefatos por etapa e autorização |

Bun é avaliado como ferramenta. A implementação em Zig é tema distinto da experiência de uso. Convenções do Rails e testes do RSpec pertencem ao ecossistema Ruby.
