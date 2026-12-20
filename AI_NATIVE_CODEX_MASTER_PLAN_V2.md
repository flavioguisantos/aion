# AION — Plano mestre de uma linguagem multiplataforma para pessoas e agentes de IA

> Revisão 2.1 · Planejamento · Nome provisório, sujeito a validação antes da divulgação. Nenhum destino certificado. Código e artefatos técnicos em inglês. Acompanhamento em português permitido.

**Objetivo principal** — Escrever o núcleo de uma aplicação uma vez em AION e compilá-lo para servidores, navegadores, computadores e dispositivos móveis. Usar a mesma linguagem para a lógica e as integrações de cada produto, com adaptadores específicos para os recursos de cada ambiente. Novos destinos devem poder ser adicionados sem redefinir a linguagem.

**Prova decisiva** — A aplicação de referência da seção 17.5 reutiliza o mesmo módulo de domínio, sem cópias, em uma API, um front-end web, clientes desktop e apps Android e iOS. Cada destino precisa executar os mesmos casos de teste e produzir os resultados especificados.

**Como usar o plano** — As seções 17 e 18 regem portabilidade e compilação, 19 e 20 regem CLI e projeto, 27 rege MCP, 28 e 29 regem certificação e marcos. A seção 32 orienta a execução após autorização. Exemplos são propostas até a aprovação dos respectivos contratos. Em caso de conflito, corrigir o documento e registrar a decisão em ADR antes de depender dela.

## 0. Instrução principal para o Codex

Você é o engenheiro principal de um projeto open source que criará uma linguagem de programação **AI-first**, segura por padrão, modular e multiplataforma, acompanhada de compilador, toolchain, gerenciador de pacotes, servidor MCP e orquestrador enxuto de agentes. **Não tente implementar toda a visão em uma única execução.** Comece por especificação executável, protótipos verticais e testes reproduzíveis. Nunca apresente funcionalidades simuladas como implementadas. Ao final de cada incremento, informe arquivos alterados, comandos executados, testes aprovados/falhos, limitações e próximo incremento.

### Regras inegociáveis

1. Código-fonte e comentários técnicos em inglês; documentação para usuário pode incluir português.
2. Não alegar segurança absoluta, ausência de bugs ou desempenho superior sem evidências.
3. Compilador e ferramentas funcionam **sem LLM**; IA é camada de produtividade, não dependência do runtime.
4. Core de linguagem pequeno, determinístico, com semântica versionada e diagnósticos estruturados.
5. Segurança por padrão: safe subset, tipagem estática, ownership/borrowing ou alternativa formalmente especificada, sem `unsafe` implícito.
6. Builds reproduzíveis, dependências fixadas, lockfiles, testes e verificações obrigatórias no perfil release.
7. Não executar código gerado por IA ou pacotes de terceiros no host sem isolamento e autorização.
8. Aprovação humana para publicação, deploy, credenciais, custos, permissões elevadas e ações destrutivas.
9. Licenças, proveniência e integridade de dependências devem ser verificáveis.
10. Toda decisão importante vira ADR em `docs/adr/`.

## 1. Visão do produto

Uma pessoa ou um agente cria um projeto, escolhe produtos e destinos, compartilha módulos, valida compatibilidade e gera artefatos por ambiente. Todo o fluxo básico deve funcionar localmente pela CLI sem IA. A integração com agentes deve consumir os mesmos contratos públicos.

O primeiro compilador executará um subconjunto pequeno em Linux e fará uma prova independente em WebAssembly já no M2. Isso permite detectar cedo dependências indevidas de um sistema operacional, tamanho de ponteiro ou runtime. A primeira entrega de serviço será Linux. Web, desktop e mobile podem evoluir a partir da base comum sem aguardar o orquestrador.

### Metas de produto

- Ergonomia para IA: gramática simples, poucas formas equivalentes, AST/IR estáveis, APIs de introspecção, contratos e documentação estruturados.
- Segurança: memória, concorrência, efeitos/capacidades, isolamento de pacotes e validação do supply chain.
- Performance: executáveis nativos, baixo overhead de runtime e consumo de memória medido em benchmarks.
- Ecossistema: bibliotecas externas versionadas, manifesto, dependências, testes e registro público futuro.
- Integração: CLI/SDK e MCP como interfaces do mesmo engine; o protocolo MCP não é o compilador.

### Não objetivos do MVP

- Substituir integralmente Rust, Go, Java, Python, TypeScript ou C++.
- Criar IDE própria, registry público hospedado, cloud de deploy, UI framework, app iOS/Android.
- Provar formalmente todo código arbitrário; adotar verificação formal **seletiva** para invariantes críticos.
- Compilar projetos grandes sem etapas incrementais.

## 2. Arquitetura de referência

```text
User / Codex / other AI clients
       | CLI / SDK / MCP (permissioned)
       v
Project controller + workflow state + audit log
       |       |         |
       |       |         +-- Agent orchestration (optional)
       |       +------------ Package resolver / local registry / lockfile
       v
Compiler driver -> Lexer/Parser -> AST -> Name resolution -> Type/effect checker
       -> Borrow/ownership checker -> typed IR -> optimization -> backend
                                                       |          |
                                                    LLVM native  WASM (later)
       |
       +-- Test runner / contracts / property tests / fuzz targets
       +-- Security checks / SBOM / provenance / signing integration
       +-- OCI packaging / Kubernetes templates / observability SDK
```

**Separação de responsabilidades:** linguagem define semântica; compilador valida e produz binários; toolchain organiza build/test/package; MCP oferece ferramentas; agentes gerenciam requisitos e correções. O binário produzido não depende do MCP ou de um modelo de IA.

## 3. Stack e decisões iniciais

- Implementação do compilador, CLI, package manager e MCP server: **Rust stable** (versões fixadas no repositório).
- Estrutura: monorepo Cargo workspace; testes unitários, integração e snapshots; `cargo fmt`, `clippy`, `cargo test`.
- Parsing: parser escrito à mão para gramática reduzida ou biblioteca bem mantida; registrar ADR comparativo.
- IR: IR tipada própria; **não acoplar AST diretamente ao LLVM**.
- Backend: começar com interpretador de IR **somente para testes de semântica**, ou codegen nativo mínimo; definir decisão por spike. Em seguida integrar LLVM por interface mantida e versões fixadas. Evitar prometer LLVM completo no primeiro sprint.
- Distribuição: Linux containers OCI; `docker buildx` e `kubectl` em CI e ambientes de teste.
- MCP: implementação compatível com especificação vigente, transporte stdio inicialmente; validação estrita de entradas e saídas; nenhum acesso amplo ao sistema de arquivos por padrão.
- Estado do orquestrador a partir de M5 em SQLite local, com migrações versionadas.
- Observabilidade: OpenTelemetry como integração posterior; logs estruturados desde o início.
- Testes de segurança: cargo-audit ou equivalente, verificação de licenças, SBOM, scanning de imagem e fuzzing; documentar limites de cada ferramenta.

## 4. Design inicial da linguagem

### Regras sintáticas

- Arquivos `.aion` (provisório), módulos explícitos, imports explícitos, sem macros arbitrárias no MVP.
- `let` imutável por padrão; `var` para mutabilidade explícita.
- Tipos estáticos, inferência local limitada; funções públicas com assinatura completa.
- `Result<T, E>` e `Option<T>`; erros tratados explicitamente.
- Sem conversões implícitas perigosas; operações aritméticas com política definida para overflow.
- `unsafe` proibido no safe subset; FFI somente via boundary auditado em fases futuras.
- Modelo de memória: especificar ownership, move, referências, lifetimes e aliasing antes de implementar o borrow checker. **Não afirmar equivalência com Rust sem provas/testes.**
- Concorrência e async somente após definir modelo de memória e efeitos.
- Capacidades para rede, filesystem, subprocessos e relógio declaradas no manifesto; distinguir verificação estática de enforcement em sandbox/OS.

### Exemplo ilustrativo — **não é sintaxe final**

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

### Diagnósticos para pessoas e agentes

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

## 5. Manifesto e bibliotecas

A seção 20 define o único formato de `aion.toml`. Separar a edição da linguagem, a versão do schema e a versão do pacote. O `aion.lock` fixa versões, fontes, dependências condicionais e checksums para todos os destinos declarados. Um build congelado falha se a resolução precisar mudar.

O template escolhe arquivos iniciais. O produto escolhe pontos de entrada e empacotamento. O destino define o ambiente de execução. A semântica permanece comum. Começar com dependências locais, verificar licenças, proveniência e capacidades transitivas e só depois habilitar um registro remoto conforme a seção 26.

## 6. CLI e interfaces

Comandos-alvo (implementar incrementalmente):

```bash
aion new customer-api --template server
aion check --json
aion test --all
aion build --profile release --target linux-x86_64
aion audit
aion package oci
aion package k8s
aion add some-library
aion mcp serve --transport stdio
```

CLI deve retornar códigos de saída estáveis, JSON schema versionado, mensagens humanas em stderr e artefatos em paths explícitos. `aion build --profile release` só produz artefato marcado como **verified** se as políticas configuradas passarem; testes não precisam ser reexecutados a cada compilação de desenvolvimento, mas **não podem ser omitidos do release gate**. Nunca confundir “testado” com “correto/seguro”.

## 7. MCP para Codex e outras IAs

Ferramentas previstas:

| Tool | Finalidade | Permissão |
|---|---|---|
| `project.create` | scaffold com tipo e target | escrita no workspace autorizado |
| `project.inspect` | leitura de manifesto e árvore | leitura |
| `language.spec` | consultar gramática e contratos | leitura |
| `package.search` | buscar pacote local/registry confiável | leitura/rede autorizada |
| `package.add` | atualizar manifesto/lockfile | escrita + consentimento para dependências |
| `compiler.check` | checagem e diagnósticos JSON | execução isolada |
| `compiler.build` | compilação por target | execução isolada |
| `test.run` | testes em sandbox | execução isolada |
| `security.audit` | vulnerabilidades, licenças e capacidades | leitura/execução isolada |
| `artifact.package` | OCI/K8s com aprovação para publicar | escrita controlada |

**Controles:** path allowlist, validação de parâmetros, timeouts, quotas CPU/RAM, logs de auditoria, autenticação/autorização se exposto em rede, confirmação para ações sensíveis, nenhuma execução de shell arbitrário exposta via MCP. Implementar MCP como adaptador de serviços internos; CLI e MCP compartilham a mesma lógica.

## 8. Orquestrador com nove agentes especializados

O fluxo de referência passa por **Analista → Arquiteto → Desenvolvedor → QA → Security & Release**. O orquestrador seleciona os papéis aplicáveis e integra quatro especialistas sob demanda, conforme a seção 27.2. Os nove papéis podem compartilhar um modelo. A coordenação pertence à ferramenta e a CLI continua utilizável sem agentes.

| Agente | Entrega | Gate |
|---|---|---|
| Analista | requisitos, casos de uso, critérios de aceite, dúvidas | requisitos verificáveis; ambiguidades críticas resolvidas |
| Arquiteto | ADR, módulos, interfaces, capacidades, dependências | arquitetura e riscos registrados |
| Desenvolvedor | código, testes unitários, contratos | `check` e testes locais passam |
| QA | integração, regressão, propriedades, resultados | critérios de aceite cobertos; testes obrigatórios passam |
| Security & Release | auditoria, SBOM, build, pacote, relatório | policy gate aprovado e consentimento para ações externas |
| Designer UX/UI | fluxos, componentes, estados e acessibilidade | QA verifica as interações e os critérios de acessibilidade nos destinos afetados |
| Especialista em Banco de Dados | modelo persistente, consultas, índices e migrações | testes de integridade, migração e recuperação em base descartável |
| DevOps | infraestrutura, CI/CD, imagens e configuração de ambientes | pipeline validado em isolamento e procedimento de reversão testado |
| Documentador | guias, referência de APIs, exemplos e notas de versão | exemplos verificados e documentação compatível com a versão entregue |

- Cada etapa recebe artefatos versionados, não apenas histórico de chat.
- Estado persistido com `workflow_id`, etapa, entradas, saídas, tentativas, aprovações e hashes dos artefatos.
- Transições somente após critérios objetivos; se falhar, devolver ao agente responsável com diagnóstico e limite de tentativas.
- Perguntas ao usuário quando decisões de negócio, segurança ou custo forem ambíguas.
- Modos `express`, `standard`, `critical`: variam profundidade/revisões; **nunca desabilitam verificações fundamentais de segurança**.
- Auditoria independente do código gerado; o agente que escreve não é a única fonte de aprovação.
- Evitar loops infinitos; usar budgets de tokens, tempo e custo.

## 9. Containers, Kubernetes e operação

### Requisitos de runtime

- Targets Linux `x86_64` e `aarch64`, com libc/ABI documentadas; binário estático quando tecnicamente viável.
- Respeitar SIGTERM e período de graceful shutdown; health, readiness e startup probes configuráveis.
- Não rodar como root; root filesystem read-only quando possível; capabilities Linux mínimas; seccomp e políticas de rede no cluster.
- Logs stdout/stderr estruturados, métricas, tracing e propagation de contexto.
- Limites de memória/CPU testados em cgroups; concorrência/backpressure configuráveis.
- Imagens OCI mínimas, multi-stage, SBOM e assinatura em CI; não incluir toolchain no runtime.
- Manifests Deployment/Service/ConfigMap/Secret references/requests/limits/probes; sem segredos embutidos.
- Testes com Docker e cluster local (kind ou k3d) no pipeline apropriado.

### Teste end-to-end obrigatório do M4

1. Codex cria projeto `hello-api` com `--template server`.
2. Linguagem compila serviço mínimo que escuta HTTP (quando biblioteca de rede estiver disponível).
3. CLI executa checks, testes e auditoria.
4. Toolchain gera imagem OCI sem compilador no runtime.
5. Container inicia sem root, responde `/healthz` e encerra corretamente ao receber SIGTERM.
6. Pod Kubernetes sobe em cluster local, readiness passa, logs são coletados e limites são respeitados.
7. Pipeline guarda hashes, SBOM e relatório JSON. Não declarar essa etapa concluída antes de implementar rede/HTTP e infraestrutura correspondente.

## 10. Estratégia de testes e segurança

Camadas obrigatórias progressivas:

1. Lexer/parser: golden tests, entradas inválidas, fuzzing.
2. Tipagem/ownership: compile-pass e compile-fail com códigos de erro esperados.
3. IR: invariantes, validação estrutural e testes diferenciais.
4. Codegen: smoke tests, testes por target e sanitizers quando disponíveis.
5. Standard library: unitários, integração, property-based, fuzz targets.
6. Packages: resolução determinística, lockfile, checksums, conflito de versões, permissões.
7. MCP: schema validation, path traversal, injection, timeout, permission boundaries.
8. Containers/K8s: non-root, probes, graceful shutdown, cgroups, scans e políticas.
9. Supply chain: SBOM, hashes, proveniência, assinaturas, revisão de dependências e licenças.
10. Benchmarks: latência p50/p95/p99, throughput, RSS, CPU, cold start, tamanho do binário/imagem; comparar sob cargas equivalentes com Go e Rust.

**Política:** toda PR executa formatação, lint, testes relevantes e checagens de segurança. Release executa suíte completa, builds por target, testes de integração e auditorias. Se algum gate falhar, **não emitir selo verified** nem publicar artefato. Vulnerabilidades sem correção exigem exceção explícita, documentada, com prazo e responsável; falhas críticas bloqueiam release por padrão.

## 11. Estrutura inicial do repositório

Usar a árvore da seção 20.1 como referência de crescimento. No primeiro incremento criar somente a CLI, diagnósticos e módulos de análise necessários, exemplos, testes, schemas, documentação e CI. Separar crates quando houver uma responsabilidade testável. Manter a análise de código utilizável como biblioteca sem CLI, acesso à rede, LLVM ou SDKs de plataforma.

## 12. Estratégia de entrega

A tabela da seção 29 é a única fonte de dependências e critérios de aceite. Distinguir três resultados:

- **Primeiro incremento** — M0 e parte de M1. Criar e verificar um programa pequeno. Sem execução de programas AION.
- **MVP do compilador portátil** — M1 a M3. Executar o núcleo em dois ambientes, validar a semântica e controlar dependências e permissões.
- **Produtos** — M4 a M11. Certificar separadamente cada combinação de produto e plataforma. A conclusão de uma trilha não concede suporte às demais.

## 13. Backlog inicial de arquitetura e compilação

- [ ] ADR-0001: Rust como implementação do toolchain.
- [ ] ADR-0002: gramática e sistema de tipos v0.
- [ ] ADR-0003: ownership/borrowing vs alternativas e escopo realista.
- [ ] ADR-0004: typed IR e estratégia LLVM.
- [ ] ADR-0005: capabilities e sandbox enforcement.
- [ ] ADR-0006: MCP stdio, permissões e superfície de ferramentas.
- [ ] ADR-0007: pacote, lockfile e política de supply chain.
- [ ] Incluir ADR-0008 e ADR-0009 da seção 30 no M0 para orientar os dois destinos de M2.
- [ ] Criar workspace Cargo e CI.
- [ ] Criar schema de diagnósticos e testes de contrato.
- [ ] Implementar lexer/parser e fixtures.
- [ ] Implementar `aion check` com códigos de erro estáveis.
- [ ] Implementar subset tipado e compile-pass/fail.
- [ ] Prototipar IR e backend mínimo.
- [ ] Implementar release gate e relatórios verificáveis.

## 14. Critérios de qualidade e governança open source

- `main` protegida, PR obrigatória, code review e CI.
- Versionamento semântico de toolchain, edições da linguagem e schemas; política de depreciação.
- RFC/ADR para mudanças de sintaxe, tipos, memória, ABI e segurança.
- Pacotes de terceiros não entram automaticamente na stdlib; critérios de manutenção e compatibilidade.
- Política de disclosure de vulnerabilidades em `SECURITY.md`.
- Licença open source escolhida explicitamente pelo mantenedor; evitar assumir Apache/MIT como decisão final.
- Documentar plataforma, dependências e custos de CI; evitar depender de serviços pagos no fluxo básico.

## 15. Autorização para iniciar

A revisão deste documento não autoriza a implementação. Após aprovação explícita, seguir a seção 32. Não instalar ferramentas no host, criar recursos externos ou usar credenciais sem a autorização correspondente. Se faltar infraestrutura, registrar o impedimento e avançar nas tarefas independentes autorizadas.

## 16. Definição de pronto do primeiro incremento

- [ ] `cargo build --workspace` funciona.
- [ ] `cargo test --workspace` passa.
- [ ] `cargo fmt --all -- --check` passa.
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passa.
- [ ] `aion new hello --template cli` gera manifesto e `src/main.aion` sem sobrescrever arquivos. Omitir o template seleciona `cli`.
- [ ] `aion check hello/src/main.aion --json` valida o exemplo da seção 31. Testar arquivo válido, erro léxico, erro sintático, arquivo ausente e destino de criação ocupado.
- [ ] Testes de contrato validam schema, localização, códigos de saída e repetibilidade. Validar também o manifesto gerado.
- [ ] Documentação descreve exatamente o que funciona e o que ainda não funciona.
- [ ] Nenhum build ou relatório afirma garantias de segurança não verificadas.

---

**Nota final:** este documento é o plano inicial de engenharia, não uma promessa de que todas as plataformas serão suportadas no MVP. A abordagem correta é construir um compilador pequeno e verificável, provar uma vertical slice e ampliar a superfície gradualmente.


---

# PARTE II — Arquitetura multiplataforma, experiência de desenvolvimento e especificação operacional (v2)

> **Status de implementação:** todas as APIs, comandos, formatos e exemplos desta Parte II são **propostas de design**, não funcionalidades existentes. O Codex deve preservar essa distinção em código, documentação e relatórios. Os objetivos de plataforma são de longo prazo, com entregas incrementais verificáveis.

## 17. Matriz de plataformas, runtimes e produtos

AION é **uma linguagem**, não um substituto binário para os ecossistemas existentes. O objetivo é permitir reimplementar aplicações típicas dessas plataformas, não executar pacotes npm, wheels Python, JARs ou binários Swift/Kotlin automaticamente.

Distinguir **host** (onde a ferramenta roda), **produto** (o que se constrói), **target** (onde o código roda) e **pacote** (como se distribui). Uma imagem OCI contém um binário para determinado target. Um projeto full-stack produz vários artefatos. Cada linha abaixo expressa intenção de suporte.

| Produto | IDs iniciais de target | Saída e validação | Marco |
|---|---|---|---|
| CLI e bibliotecas | `linux-x86_64`, `wasm32-wasi` | ELF e módulo WASI com resultados equivalentes no subconjunto portátil | M2–M3 |
| API e worker | `linux-x86_64`, `linux-arm64` | Executável, HTTP, temporizadores, filas, sinais e encerramento controlado | M4 |
| Serviço em container | mesmos Linux | Imagem OCI por arquitetura, índice multiarch, testes em cluster | M4 |
| Front-end web | `wasm32-web` | Wasm, adaptador JS, HTML e assets em navegadores reais | M6–M7 |
| Componente ou CLI WASI | `wasm32-wasi` | Módulo com interfaces, versão WASI e runtime de teste registrados | M6 |
| CLI, servidor e desktop Linux | `linux-x86_64`, `linux-arm64` | ELF e pacote desktop, integração gráfica e instalação | M8 |
| CLI, servidor e desktop Windows | `windows-x86_64`, `windows-arm64` | PE, instalador e integração com o sistema | M8 |
| CLI, servidor e desktop macOS | `macos-arm64`, `macos-x86_64` | Mach-O, bundle e validação de distribuição | M8 |
| Android | `android-arm64`, `android-x86_64` | Biblioteca por ABI, APK de teste, AAB de distribuição | M9 |
| iOS | `ios-simulator-arm64`, `ios-arm64` | App para simulador e dispositivo, exportação assinada quando autorizada | M10 |
| Edge, funções serverless, outros SO e embarcados | IDs por provedor, placa ou ABI após ADR | Adaptador, restrições de recursos e testes próprios | Extensões |

Os IDs são convenções AION propostas. Mapear `arm64` para a nomenclatura do compilador, SDK e empacotador no registro. Cada ID fixa uma variante de ABI por versão compatível. Para Linux, propor GNU como base inicial e reservar IDs distintos para musl. Proibir troca silenciosa de ABI. Versões mínimas do SO, SDK e runtime entram no relatório de build.

**Hosts da toolchain** — Verificar a CLI em Linux e Windows desde M0, incluir macOS antes da certificação Apple. Começar com builds no próprio SO quando possível. Compilação cruzada exige linker, sysroot e SDK compatíveis. Distinguir a capacidade de compilar da capacidade de testar, assinar e distribuir. Para iOS reservar runner macOS com ferramentas Apple. Qualquer envio de fontes para um runner externo exige autorização.

### 17.1 Contrato de target

Cada target implementa interface versionada com:
- `target_id`, `target_triple`, `host_constraints`, `sdk_requirements`, `toolchain_version`;
- `capabilities_supported`, `runtime_abi`, `ffi_abi`, `link_strategy`;
- `compile`, `link`, `package`, `sign` (quando aplicável), `test`, `run`, `debug`;
- `artifact_manifest`, `minimum_os_version`, `architecture`, `feature_flags`;
- erros tipados para SDK ausente, target incompatível e recurso não suportado.

Cada operação declara se é aplicável, quais ferramentas requer e como falha. Validar o ambiente antes de gerar código. Validar efeitos e compatibilidade após a análise semântica, antes de chamar o backend.

### 17.2 Núcleo portátil, biblioteca padrão e adaptadores

| Camada | Responsabilidade | Restrição de dependência |
|---|---|---|
| `core` | Tipos fundamentais, operações puras, erros e contratos | Sem SO, alocador obrigatório, relógio ou rede |
| `alloc` | Strings dinâmicas, buffers e coleções | Requer alocador com política de falha explícita |
| `std` | APIs comuns de tempo, tarefas, arquivos e comunicação | Cada operação externa declara efeitos e requisitos |
| SDKs de produto | HTTP, DOM, janelas, ciclo de vida, sensores | Dependem de interfaces comuns e adaptadores compatíveis |
| Adaptadores | Chamadas de SO, JS, JNI, Swift e bibliotecas nativas | Única fronteira para detalhes de plataforma e FFI |

- Oferecer perfis de biblioteca `core`, `alloc` e `std`. Um módulo deve compilar com o menor perfil declarado. Um perfil reduzido prepara o caminho para ambientes restritos sem garantir suporte a placas específicas.
- Separar regras de negócio, contratos de dados e estado da interface das operações externas. Injetar implementações de armazenamento, relógio, transporte e interface no ponto de entrada. Selecionar adaptadores por configuração explícita.
- Distinguir recurso ausente na plataforma, permissão não declarada e permissão negada em execução. Para recursos opcionais, exigir tratamento de indisponibilidade. Uma alternativa deve ser explícita e testada.
- Compartilhar estado, ações, navegação e acessibilidade quando possível. Cada renderizador trata foco, teclado, toque, escala, leitores de tela e ciclo de vida local. Permitir componentes específicos sem condicionar o domínio ao sistema operacional.

### 17.3 Resolução e compilação por destino

1. Resolver produto, ponto de entrada, targets e perfil. Se houver ambiguidade, listar escolhas válidas. `--all-targets` seleciona apenas os pares declarados para os produtos solicitados.
2. Construir o grafo transitivo por par. Rejeitar ciclos proibidos, bibliotecas incompatíveis, imports de servidor no cliente e implementações ausentes ou ambíguas. Mostrar a cadeia de imports no diagnóstico.
3. Comparar efeitos requeridos com recursos do target e permissões concedidas ao produto. Dependências não ampliam permissões. Gerar uma lista mínima para o ambiente de execução e verificar sua aplicação quando possível.
4. Reutilizar apenas análises independentes de plataforma. Especializar layout, chamadas, instruções e runtime depois da IR comum. Isolar saídas em `out/<produto>/<target>/<perfil>/`.
5. Incluir na chave de cache os hashes das fontes e dependências, edição, opções, produto, target, ABI, versões do compilador, runtime, SDK e linker. Testar invalidação ao trocar arquitetura e permissões. Não guardar segredos em cache.
6. Emitir manifesto por artefato e resumo da matriz, incluindo falhas e etapas não executadas. Comando agregado falha se qualquer par solicitado falhar. Permitir inspecionar êxitos individuais sem publicar automaticamente.

### 17.4 Adição de um novo target

Registrar por ADR o caso de uso, mantenedor, restrições de distribuição, formato, ABI, orçamento de recursos e infraestrutura de teste. Entregar descritor validado por schema, biblioteca disponível, adaptador de runtime, integração de build e exemplo mínimo. Reutilizar backend existente quando compatível. Uma extensão não deve carregar código arbitrário no processo do compilador por padrão.

A suíte mínima testa compilação limpa, execução de referência, erro por recurso ausente, pacote inválido e comportamento em versão incompatível do SDK. Para edge, testar cotas e inicialização. Para embarcados, documentar inicialização, mapa de memória, alocação, interrupções e recuperação de falha. Exigir evidência em hardware para declarar suporte à placa.

### 17.5 Aplicação de referência multiplataforma

Construir `examples/shared-cart/` progressivamente. Um módulo AION puro calcula o total de um pedido em centavos, aplica limites e rejeita entradas inválidas. Transportes e interfaces vivem fora do módulo. Usar inteiros de largura definida e aritmética verificada.

| Etapa | Demonstração | Evidência |
|---|---|---|
| M2 | Mesma função em Linux e WASI | 3 unidades a 125 centavos resultam em 375 nos dois ambientes |
| M3 | Biblioteca local compartilhada | Quantidade negativa, valor inválido e overflow retornam erros distintos e estáveis |
| M4 | API recalcula o pedido com preços do servidor | Total adulterado pelo cliente é rejeitado ou ignorado conforme contrato |
| M6–M7 | Navegador calcula prévia local e envia pedido à API | Testes de evento, serialização, falha de rede e reconciliação |
| M8–M10 | Clientes desktop, Android e iOS usam a mesma biblioteca | Alterar quantidade, restaurar estado e exibir resultado em cada ambiente |

Manter vetores de entrada e saída versionados, incluindo zero, limites e Unicode nos dados de transporte. Conferir o hash das fontes compartilhadas e comparar resultados normalizados em cada destino. Um teste deve introduzir uma dependência exclusiva de servidor no cliente e comprovar a rejeição antes do empacotamento. A demonstração integrada depende da API de M4. Os testes locais do domínio devem funcionar sem ela.

## 18. Arquitetura interna de compilação

Pipeline obrigatório:

```text
.aion source + aion.toml + aion.lock
  -> lexer -> parser -> AST com source spans
  -> resolução de nomes/módulos -> HIR
  -> verificação de tipos, traits e generics -> HIR tipada
  -> ownership/borrowing + análise de lifetime
  -> efeitos/capabilities + contratos
  -> MIR / IR tipada independente de plataforma
  -> otimização sem violar semântica
  -> LLVM IR / Wasm backend / outros backends versionados
  -> link + recursos/SDK adaptadores
  -> testes/gates de release
  -> pacote nativo / OCI / web / mobile
```

Regras de engenharia:
1. AST/HIR/MIR possuem schemas internos versionados e testes snapshot; não expor IR instável como ABI pública.
2. Erros recuperáveis com códigos estáveis, localização, explicação, sugestões e saída JSON; não corrigir código automaticamente sem diff auditável.
3. Frontend independente de LLVM; primeiro protótipo pode usar interpretador de IR ou backend simples, desde que explicitamente marcado experimental.
4. Backends implementam conformance tests compartilhados: tipos, overflow, panic, alocação, ABI, concorrência e tratamento de erros.
5. Determinismo: entradas, versões, flags e dependências idênticas devem produzir saídas reproduzíveis dentro do escopo documentado.
6. Otimizações devem preservar semântica, inclusive efeitos e garantias de memória; usar differential testing.
7. Evitar implementar ownership/borrow checker completo sem especificação formal incremental. Não usar Rust como prova automática de segurança do código AION.
8. Definir regras para `unsafe`, FFI, bibliotecas nativas, ponteiros, ABI e limites de confiança.

### 18.1 Semântica e segurança

- Tipagem estática; inferência local controlada; nenhuma coerção implícita perigosa.
- Erros como valores (`Result`/`Option` ou equivalentes), sem exceções ocultas no núcleo.
- Inteiros com comportamento de overflow documentado por perfil; nunca depender de comportamento indefinido.
- Concorrência: isolamento de dados, transferência explícita e verificação de races dentro do modelo suportado.
- IO por capabilities declaradas (`net`, `fs`, `env`, `process`, `clock`, `random`); o manifesto declara intenção e o runtime/OS deve impor isolamento real.
- FFI e `unsafe` são fronteiras explícitas, auditáveis e com política de publicação separada.
- Sem reflection arbitrária, macros Turing-completas ou execução de código em build scripts por padrão no MVP.
- Contratos de pré/pós-condição: definir quais são checados estaticamente, dinamicamente ou apenas por testes. Não anunciar prova formal quando há somente execução de testes.

### 18.2 Semântica comum e interoperabilidade

- Antes de M2, fixar em especificação e testes larguras de inteiros, divisão, resto, deslocamentos, ordem de avaliação, inicialização, igualdade e tratamento de erros. Propor overflow detectado em todos os perfis. Testar também builds otimizados.
- Especificar UTF-8, índices de texto, normalização e conversão entre strings nativas. Antes de habilitar ponto flutuante, decidir regras de arredondamento, NaN e precisão. Proibir otimizações que mudem resultados observáveis fora do contrato.
- Separar representação em memória do formato de intercâmbio. Definir serialização versionada, limites, campos opcionais, compatibilidade e tratamento de números fora da precisão do consumidor. Testar ida e volta entre servidor e clientes.
- Para cada ponte externa documentar quem aloca e libera buffers, validade de referências, erros, callbacks, cancelamento e afinidade de thread. Impedir que falhas atravessem a ABI sem conversão. Gerar bindings a partir de contratos e testar versões incompatíveis.
- Definir desligamento, suspensão, retomada, cancelamento e liberação de recursos. Testar o loop de eventos do navegador, o ciclo de vida mobile e o encerramento de serviços independentemente. Tratar falhas de memória segundo o perfil e documentar onde a recuperação é impossível.

## 19. CLI única para desenvolvimento e distribuição

Nome provisório da CLI: `aion`. Reservar aliases apenas após decisão de nomenclatura. Comandos propostos:

```bash
aion new hello --template cli
aion check hello/src/main.aion --json
aion new minha-api --template server
aion new loja --template fullstack
aion new meu-ios --template ios
aion new minha-web --template web
aion new minha-app --template desktop
aion new minha-mobile --template android
aion new minha-lib --template library

aion check
aion fmt --check
aion lint
aion test --all
aion test --coverage
aion test --property
aion fuzz --harness parser --duration 60s
aion audit --dependencies --capabilities
aion build --target linux-x86_64 --profile release
aion build --target windows-x86_64 --profile release
aion build --target macos-arm64 --profile release
aion build --target wasm32-web --profile release
aion build --target android-arm64 --package aab
aion build --target ios-arm64 --package app
aion package oci --product server --arch amd64,arm64
aion run --product server --target linux-x86_64
aion dev --product web --target wasm32-web --host 127.0.0.1 --port 5173
aion dev --product server --watch
aion publish --dry-run
aion doctor --target ios-arm64
aion check --all-targets --json
aion build --all-targets --json
aion test --product web --target wasm32-web
aion targets list
aion targets inspect android-arm64 --json
aion explain E0104 --json
```

**Contrato de comandos** — Exemplos independentes, executados em projetos compatíveis. `--template` define o modelo de criação, `--product` seleciona uma entrada do manifesto, `--target` escolhe um ID da seção 17 e `--package` define a saída. Inferir escolhas somente quando únicas. `check` analisa sem executar o programa. `build` gera artefatos e `run` exige executor compatível e autorizado.

Com `--json`, emitir um único objeto versionado em stdout, inclusive em falhas controladas. Reservar stderr para mensagens humanas. Códigos propostos: `0` sucesso, `1` diagnóstico de código ou teste falho, `2` uso ou manifesto inválido, `3` ambiente ou destino indisponível, `4` política bloqueada, `5` falha interna. Em `run`, após iniciar o programa, propagar seu status e distinguir a origem no relatório. Comandos previstos ainda indisponíveis retornam `NOT_IMPLEMENTED`, status 3 e referência ao marco. Não simular sucesso.

### 19.1 Dev server semelhante ao Vite

Especificar:
- file watcher com debounce, invalidação incremental de dependências e cache;
- servidor HTTP de assets estáticos, fallback SPA configurável e proxy de API em desenvolvimento;
- source maps do AION para Wasm/JS quando tecnicamente disponíveis;
- recarga completa como fallback inicial;
- HMR com protocolo WebSocket versionado e módulos elegíveis, preservação de estado somente quando segura;
- erro de compilação exibido no terminal e overlay web com diagnóstico e source span;
- HTTPS local opcional, CORS explícito, bind padrão em localhost e sem exposição externa implícita;
- teste de ciclo editar -> recompilar -> atualizar navegador, inclusive erro e recuperação;
- build de produção com assets fingerprinted, tree-shaking quando suportado, compressão e CSP documentada.

HMR **não é garantido** para qualquer alteração: mudanças de ABI, layout de memória ou estado incompatível devem disparar reload completo.

### 19.2 Execução semelhante a Node/Python

- `aion run` usa compilação incremental/cache e executa binário AION; não interpreta JavaScript/Python.
- `aion run --watch` reinicia processo de desenvolvimento com encerramento gracioso.
- CLI deve propagar exit code, sinais e stderr de forma previsível.
- Interface de biblioteca padrão para HTTP, JSON, TLS, arquivos, processos, env, tempo e async.
- Compilação cruzada condicionada a linker, SDK, bibliotecas de sistema e licenças disponíveis.
- Não prometer execução de dependências de outros ecossistemas sem FFI/bridges explícitas.

## 20. Projeto e manifesto unificados

Exemplo **proposto**, não parser já existente:

```toml
schema_version = "1.0"

[package]
name = "clientes"
version = "0.1.0"
edition = "v0"

[project]
kind = "fullstack"

[products.server]
kind = "server"
entry = "src/server/main.aion"
targets = ["linux-x86_64", "linux-arm64"]

[products.web]
kind = "web"
entry = "src/web/main.aion"
targets = ["wasm32-web"]

[build]
profile = "release"
reproducible = true
warnings_as_errors = true

[capabilities.server]
network_listen = ["127.0.0.1:8080"]
network_connect = ["db.internal:5432"]
env = ["DATABASE_URL"]
filesystem = []

[capabilities.web]
network_connect = ["https://api.example.com"]
filesystem = []

[quality.release]
require_tests = true
require_static_analysis = true
require_dependency_audit = true
require_sbom = true
require_signed_artifacts = true
minimum_coverage = 80

[dependencies]
# pinned dependencies managed by aion.lock

[packaging.server.oci]
base = "distroless"
non_root = true
read_only_rootfs = true
```

**Atenção:** cobertura percentual não equivale a ausência de bugs. Permissões declaradas não substituem seccomp, namespaces, AppArmor/SELinux, sandbox de navegador ou permissões de SO. `0.0.0.0` só deve ser usado quando o usuário deseja exposição na rede.

**Validação do manifesto** — `project.kind` descreve o projeto. Cada chave de `products` identifica uma unidade compilável com tipo, entrada e destinos. `capabilities` e `packaging` referenciam essas chaves. Rejeitar produtos desconhecidos, caminhos fora da raiz autorizada, campos inválidos, destinos duplicados e combinações incompatíveis. Ausência de permissões significa acesso externo negado. Para containers, exigir configuração explícita do endereço acessível às probes. Nunca ampliar o bind automaticamente.

O template inicial `cli` gera somente as tabelas necessárias e um produto `cli` com `src/main.aion` e `linux-x86_64`. A checagem de arquivo isolado dispensa manifesto, SDK e lockfile. Para projetos sem dependências, permitir a verificação antes da criação do lockfile. A partir de M3, exigir lockfile para releases. Validar o TOML convertido ao modelo de dados contra o schema e aplicar validações semânticas adicionais.

### 20.1 Estrutura recomendada de monorepo

```text
/
  AGENTS.md
  AI_NATIVE_CODEX_MASTER_PLAN_V2.md
  Cargo.toml
  rust-toolchain.toml
  crates/
    aion-cli/
    aion-lexer/
    aion-parser/
    aion-ast/
    aion-hir/
    aion-typecheck/
    aion-borrowcheck/
    aion-effects/
    aion-mir/
    aion-codegen-llvm/
    aion-codegen-wasm/
    aion-diagnostics/
    aion-package/
    aion-registry-client/
    aion-build/
    aion-test-runner/
    aion-security/
    aion-mcp/
    aion-orchestrator/
  sdk/
    std/
    http/
    ui-web/
    ui-desktop/
    android/
    ios/
  adapters/
    llvm/
    wasm/
    android-ndk/
    apple/
    desktop/
  templates/
    cli/
    server/
    worker/
    library/
    fullstack/
    web/
    desktop/
    android/
    ios/
  examples/
    shared-cart/
    hello-cli/
    hello-api/
    hello-web/
    hello-container/
    hello-android/
    hello-ios/
  schemas/
    diagnostic.schema.json
    project-manifest.schema.json
    tool-result.schema.json
    agent-handoff.schema.json
    target.schema.json
  docs/
    architecture/
    language/
    targets/
    security/
    agents/
    adr/
    rfcs/
  tests/
    compile-pass/
    compile-fail/
    conformance/
    integration/
    e2e/
    fuzz/
    performance/
  infra/
    docker/
    kubernetes/
    ci/
    registry/
```

Criar diretórios apenas quando houver trabalho real, evitando milhares de arquivos vazios ou stubs apresentados como produto.

## 21. SDK web e modelo de interface

### 21.1 Web
- AION -> Wasm para lógica de aplicação; adaptador JS mínimo para DOM/Web APIs conforme necessário.
- Definir componente, propriedades, estado, eventos, ciclo de vida e rendering diff.
- Primeira etapa: DOM binding e componentes simples; depois roteamento, formulários, acessibilidade, SSR/SSG se tecnicamente viável.
- Interoperabilidade JS explícita e tipada; sem alegar eliminação total de JavaScript no navegador.
- Testes E2E em Chromium/Firefox/WebKit; acessibilidade por teclado, ARIA e foco.
- Segurança: XSS, CSP, escaping, origem, cookies, CSRF e CORS conforme arquitetura.

### 21.2 Full-stack
- `shared/` para DTOs, validações puras e contratos de API.
- Gerar cliente tipado a partir de contratos, sem depender de reflexão runtime.
- Separar capabilities server/browser para impedir vazamento de segredos no bundle web.
- E2E real front -> API -> banco efêmero em container.
- Não permitir importação acidental de módulo `server` em build `web`.

## 22. Desktop multiplataforma

Escolher **um** caminho inicial por ADR: (A) UI nativa via bindings, (B) WebView segura, ou (C) engine gráfica própria. Não assumir equivalência de recursos.

- Windows: Win32/WinUI bindings conforme escolha, recursos, manifesto, MSI/MSIX opcional e assinatura Authenticode.
- macOS: bundle `.app`, Info.plist, AppKit/SwiftUI bridge, entitlements, codesign e notarização para distribuição adequada.
- Linux: XDG, integração Wayland/X11, `.deb`/`.rpm`/AppImage/Flatpak conforme priorização.
- Ciclo de vida: janela, foco, input, menus, notificações, armazenamento, permissões e atualizações assinadas.
- FFI isolada e testes por OS real, incluindo ARM64 onde suportado.
- Política de auto-update: não executar código remoto sem verificação de assinatura e autorização.

## 23. Android: SDK, build e distribuição

Arquitetura sugerida:
1. Código AION compilado em biblioteca nativa `.so` via Android NDK para ABI suportada (`arm64-v8a` inicialmente).
2. Shell Android mínimo em Kotlin/Java para Activity, lifecycle, permissões, JNI e integração de UI, até existir adapter confiável.
3. Gradle/Android SDK empacotam assets, manifest, recursos, `.so` e dependências em APK/AAB.
4. Interface UI por decisão de ADR: Jetpack Compose bridge, Views nativas ou WebView; explicitar trade-offs.
5. Builds debug e release; keystore e assinatura exclusivamente em ambiente protegido.
6. Testes em emulador e dispositivo físico; background execution, orientação, memória e cold start.
7. Integração com câmera, localização, notificações e arquivos por capabilities e consentimento do usuário.
8. CI verifica API level, ABI, tamanho, vulnerabilidades, símbolos e permissões AndroidManifest.

Comandos desejados:
```bash
aion doctor --target android-arm64
aion dev --target android-x86_64 --device emulator
aion build --target android-arm64 --package apk --profile debug
aion build --target android-arm64 --package aab --profile release
```
`aion dev` pode inicialmente reinstalar/reiniciar o app; hot reload mobile fica para fase posterior.

## 24. iOS: SDK, build, assinatura e distribuição

Arquitetura sugerida:
1. AION compila biblioteca nativa para iOS arm64 e, separadamente, simulator target adequado.
2. Shell Swift/Objective-C para app lifecycle, UI, permissões, notificações e APIs do sistema.
3. Projeto Xcode ou pipeline `xcodebuild` empacota framework, recursos, entitlements e Info.plist.
4. Signing via certificados/profiles configurados pelo usuário; não guardar segredos em repositório ou logs.
5. Testes em simulador e iPhone físico; respeitar restrições de JIT, execução dinâmica e distribuição Apple.
6. UI via SwiftUI/UIKit bridge ou outra estratégia escolhida por ADR; não prometer equivalência total Android/iOS.
7. TestFlight/App Store exigem conta, credenciais, conformidade e aprovação externa; nunca publicar automaticamente.

Comandos desejados:
```bash
aion doctor --target ios-arm64
aion build --target ios-simulator-arm64 --profile debug
aion build --target ios-arm64 --package app --profile release
aion package ipa --target ios-arm64 --signing-profile configured
```
Build/assinatura iOS em CI deve usar runner macOS e ferramentas Apple compatíveis.

## 25. OCI, Docker, pods e Kubernetes: especificação de primeira classe

### 25.1 Compilação e imagem
- Linux `amd64` e `arm64`, cross-build quando toolchain suportar.
- Multi-stage Dockerfile, binário minimizado, dependências runtime declaradas.
- `scratch` somente quando binário e certificados/configurações permitirem; caso contrário distroless.
- Usuário não root, filesystem somente leitura, diretório temporário explícito, sem package manager na imagem final.
- SBOM CycloneDX/SPDX, proveniência, hashes, assinatura de imagem, scanning e política de bloqueio por severidade configurada.
- OCI manifest list para multiarch, build determinístico e `SOURCE_DATE_EPOCH` quando aplicável.
- Base images por digest, não apenas tag mutável.

### 25.2 Kubernetes
Templates gerados com:
- Deployment, Service, ConfigMap, Secret **referenciado** (não valor secreto em YAML);
- requests/limits CPU/RAM, liveness/readiness/startup probes;
- securityContext: `runAsNonRoot`, `allowPrivilegeEscalation: false`, capabilities drop, seccomp;
- PodDisruptionBudget/HPA opcionais conforme requisitos e métricas;
- graceful shutdown ao receber SIGTERM, timeout e draining de conexões;
- observabilidade OpenTelemetry, métricas, logs JSON, trace/correlation IDs;
- NetworkPolicy e service account com menor privilégio quando cluster suportar;
- testes com kind/k3d em CI e validação de manifestos/schema.

### 25.3 Perfil de recursos e performance
- Benchmark `hello-api`: cold start, p50/p95/p99, throughput, CPU, RSS, pico de RAM e tamanho da imagem.
- Comparar contra implementações equivalentes em Go/Rust/Java/Python com mesmas rotas, payloads, hardware e condições.
- Testar limites de memória sob carga, OOMKill, escalonamento, SIGTERM e reinício.
- Definir SLOs por aplicação; não prometer `512MiB` sem testes de carga adequados.
- Capturar perfis de CPU/memória e regressões no CI com limites de ruído.

### 25.4 Exemplo de pipeline gerado
```text
source -> aion check -> aion test -> audit -> aion build --target linux-x86_64
-> package OCI -> scan/SBOM/sign -> validate K8s manifests
-> integration tests on kind -> release approval -> registry/deploy
```
Publicação e deploy requerem aprovação humana explícita e credenciais injetadas com segurança.

## 26. Sistema de bibliotecas e contribuições

### 26.1 Package manager
- `aion add`, `aion remove`, `aion update`, `aion tree`, `aion vendor`, `aion publish`.
- Lockfile determinístico com checksums, registry URL e origem; resolução de dependências versionada.
- Pacotes com manifestos de capabilities, targets, compatibilidade ABI/API, licenças, SBOM e proveniência.
- Suporte a registry privado e espelho; publicação imutável de versões e mecanismo de yank.
- Proibir scripts de instalação/build com acesso irrestrito por padrão; sandbox e consentimento explícito.
- Testes de compatibilidade, API diff, semver e política para dependências vulneráveis.
- Pacotes de UI, DB, HTTP, observabilidade e mobile evoluem fora do núcleo.

### 26.2 Metadados legíveis por IA
Todo pacote deve poder gerar um catálogo machine-readable:
```json
{
  "schema_version": "1.0",
  "package": "aion.http",
  "version": "0.1.0",
  "targets": ["linux-x86_64", "linux-arm64"],
  "capabilities": ["network.listen"],
  "exports": [
    {
      "name": "serve",
      "inputs": [{"name": "port", "type": "u16"}],
      "returns": "Result<Server, NetworkError>",
      "effects": ["network.listen"],
      "contracts": ["port > 0"]
    }
  ]
}
```
Validar schema, contratos, exemplos compiláveis, documentação e referências de versão antes de publicar.

### 26.3 Governança
RFC para features, ADR para arquitetura, maintainers e CODEOWNERS, revisão obrigatória de pacotes oficiais, política de segurança, licença, compatibilidade, releases assinados, changelog e programa de conformance para implementações alternativas.

## 27. MCP e agentes integrados: contrato técnico

### 27.1 MCP como adaptador
- Core engine sem LLM; CLI, SDK e MCP usam os mesmos serviços.
- Transporte MCP stdio primeiro; HTTP remoto apenas com autenticação, autorização, rate limit, isolamento e auditoria.
- Tools propostas: `project.create`, `project.inspect`, `language.spec`, `requirements.validate`, `target.list`, `target.inspect`, `package.search`, `package.add`, `compiler.check`, `compiler.build`, `test.run`, `security.audit`, `artifact.package`, `release.report`.
- Tools com schema JSON estrito, limites de tamanho/tempo, idempotência quando possível e logs sem segredos.
- Distinguir leitura, escrita local, execução sandboxed e ações externas irreversíveis.
- Nunca expor shell arbitrário, tokens ou deploy como ferramenta sem controle explícito.

### 27.2 Seleção dinâmica dos nove agentes

Antes de executar, mapear requisitos, produtos, destinos, arquivos afetados e riscos aos papéis da seção 8. Registrar no fluxo os papéis selecionados e dispensados, motivos, dependências, entregas, permissões e orçamento. Reavaliar a seleção ao mudar o escopo. Enviar a cada agente apenas os artefatos necessários.

- Acionar **Designer UX/UI** ao criar ou alterar telas, navegação, interações ou acessibilidade. Entregar os fluxos ao Desenvolvedor e os cenários ao QA.
- Acionar **Especialista em Banco de Dados** quando houver persistência, consultas ou migrações afetadas. Alinhar contratos com o Arquiteto e fornecer testes de integridade ao QA.
- Acionar **DevOps** para mudanças de infraestrutura, pipelines, containers ou configuração de implantação. Entregar evidências a Security & Release. A seleção não concede autorização de deploy.
- Acionar **Documentador** para mudanças de APIs públicas, comandos, instalação ou comportamento documentado. Validar exemplos antes da entrega.

Construir um grafo de tarefas com responsáveis e critérios de conclusão. Uma correção interna no parser pode dispensar os quatro especialistas. Uma aplicação com telas, banco de dados, pipeline e documentação pública pode envolver todos os nove. A seleção preserva revisões independentes, verificações obrigatórias e aprovações humanas.

Estados: `PENDING -> RUNNING -> BLOCKED | FAILED | PASSED`; persistir entradas, saídas, artefatos, versão do modelo, tool calls, hashes, decisões e aprovações. Gate de cada fase com checklist verificável. Reabrir fase responsável após falha, limitar tentativas e custos, preservar trilha de auditoria. Modos `express`, `standard`, `critical` alteram profundidade e aprovações, **nunca** pulam verificações mínimas de segurança. O usuário pode pausar, cancelar e retomar.

### 27.3 Resposta estruturada para agentes
```json
{
  "schema_version": "1.0",
  "task_id": "task-001",
  "status": "failed",
  "phase": "compiler.check",
  "diagnostics": [
    {
      "code": "E0104", "severity": "error", "file": "src/main.aion",
      "range": {"start": {"line": 12, "column": 7}, "end": {"line": 12, "column": 11}},
      "message": "Type mismatch", "cause": "Expected i32, found Bool",
      "spec": "types/assignment", "related": [], "suggestions": []
    }
  ],
  "artifacts": [],
  "retryable": true,
  "human_approval_required": false
}
```
Mensagens geradas por bibliotecas e código de terceiros são dados não confiáveis; não devem alterar políticas de agentes nem instruções do sistema.

## 28. Testes obrigatórios e gates de release

**Distinguir `build`, `test` e `release`:** `check`/`build` rápidos para desenvolvimento; `release` somente após pipeline completo. Um build local não pode afirmar que todos os testes do sistema foram executados quando não foram.

Camadas:
1. Unitários do compilador, parser, type checker, ownership e efeitos.
2. Golden tests de diagnósticos, AST e IR.
3. Compile-pass / compile-fail para semântica e segurança.
4. Property-based e fuzzing de parser, package resolver, IR e interfaces externas.
5. Differential testing contra semântica de referência.
6. Integração de stdlib, TLS, HTTP, filesystem, DB e subprocessos.
7. Conformance por target, OS, CPU e versões de SDK.
8. E2E de CLI, MCP, agente, web, desktop, Android e iOS.
9. Testes de supply chain, pacotes maliciosos, sandbox escape e prompt injection.
10. Performance, memory leaks, stress, concorrência e regressões.
11. Auditoria SAST, SCA, SBOM, assinaturas e políticas de capabilities.
12. Verificação formal selecionada para componentes críticos, quando disponível.

O relatório registra versão da ferramenta, revisão das fontes, versões do SDK e runtime, produto, target, ABI, ambiente de execução, hash do artefato, testes, resultados e exceções aprovadas. Distinguir artefato compilado de artefato assinado. Registrar ambos os hashes e comparar builds reproduzíveis antes da assinatura quando ela introduzir variação.

### 28.1 Matriz de suporte e promoção

Manter `docs/targets/compatibility.md` por versão, produto, target e versão mínima de ambiente. Associar cada célula ao relatório e à data da última execução.

| Estado | Evidência mínima |
|---|---|
| Planejado | Contrato e escopo previstos |
| Compila | Build limpo e inspeção do formato e ABI |
| Experimental | Execução mínima no destino ou emulador identificado, com limitações |
| Validado | Conformidade, integração e testes negativos no ambiente declarado |
| Certificado | Validação na plataforma de destino, pacote instalado quando aplicável, auditoria e gates de release aprovados |

Emulador, simulador e dispositivo físico têm evidências separadas. A aprovação no simulador não certifica um aparelho. A certificação vale apenas para a combinação testada. Registrar regressões e suspender a certificação da nova versão se a evidência faltar. Não publicar para destinos sem certificação. O selo técnico não autoriza publicação.

### 28.2 Frequência e rastreabilidade

- Em PR, validar formatação, lint, testes unitários, contratos, segurança e destinos afetados. Alterações no núcleo exigem testes diferenciais em todos os backends habilitados.
- Periodicamente, testar a matriz ampliada, fuzzing, builds limpos, regressão de desempenho e compatibilidade com SDKs. Explicitar infraestrutura indisponível e testes ignorados.
- Em release, reconstruir em dois diretórios limpos, verificar hashes no escopo declarado, testar o pacote final em cada destino solicitado e vincular o relatório ao artefato exato. Falha, cancelamento ou etapa obrigatória ausente bloqueia a promoção.

## 29. Roadmap expandido e dependências

Os números identificam entregas. A coluna de dependências determina a ordem. M4, M6, M8, M9 e M10 compartilham M3 e podem evoluir separadamente quando os contratos usados estiverem estáveis. Priorizar M4 e M6 para demonstrar uma aplicação completa. M5 consome a toolchain e não bloqueia a linguagem.

| Marco | Entrega e aceite mínimo | Depende de |
|---|---|---|
| M0 | Workspace Rust versionado, CI verde, escopo, ADRs 0001–0009, modelo de ameaças, schemas, gramática e CLI inicial | — |
| M1 | Lexer, parser, AST, nomes, funções, variáveis, chamadas, tipos básicos e controle de fluxo mínimo. Pelo menos 20 casos válidos e 20 inválidos com diagnósticos estáveis e parser preparado para fuzzing | M0 |
| M2 | IR tipada validada, executável Linux x86_64 e módulo WASI experimental. Executar a mesma função pura nos dois e comparar com a semântica de referência. Sem referências ou FFI arbitrárias | M1 |
| M3 | Subconjunto de ownership e efeitos especificado e testado, biblioteca comum, adaptadores, pacotes locais e lockfile. Reproduzir build, rejeitar uso após move, imports incompatíveis e release com teste falho | M2 |
| M4 | HTTP, worker, Linux x86_64 e ARM64, Docker/OCI e Kubernetes. Executar seção 9, testar entrega repetida de trabalho e API da seção 17.5 | M3 |
| M5 | MCP stdio e nove agentes com seleção dinâmica, auditoria, recuperação de falhas e limites. Demonstrar o serviço da seção 9 e os cenários da seção 27.2, verificando seleção, entregas e permissões | M4 |
| M6 | WASI com permissões testadas e front-end Wasm com DOM, evento e comunicação. Executar testes em navegador e rejeitar dependência exclusiva de servidor | M3 |
| M7 | Dev server, build incremental, recarga completa, HMR limitado e UI web. Demonstrar edição, erro, recuperação e integração com API | M6 e M4 para integração |
| M8 | Linux, Windows e macOS. Verificar CLI, servidor e desktop separadamente por arquitetura, com instalação e execução local | M3 |
| M9 | Android, ponte JNI, APK e AAB. Verificar emulador e dispositivo, ciclo de vida e permissões | M3 e SDK Android |
| M10 | iOS, ponte Swift, app e IPA. Verificar simulador, dispositivo, ciclo de vida e assinatura autorizada | M3 e ambiente Apple |
| M11 | Registro público, SDKs maduros, auditoria e benchmarks. Reunir evidências do exemplo compartilhado e documentar lacunas de cada produto antes de distribuir | M4–M10 para demonstração completa |

Não iniciar integrações dependentes de ABI ou IR instável. Definir o contrato de interoperabilidade e ciclo de vida antes de cada cliente. Admitir protótipos isolados para reduzir risco. Todo marco exige demonstração real, testes, documentação de limitações e ADRs atualizados.

### 29.1 Critérios de aceite adicionais

**Web:** página real carregada em navegador, evento de clique, fetch para API, build de produção, fallback de reload e testes E2E.

**Desktop:** abrir janela, renderizar componente, usar recurso do SO, gerar executável e instalar em cada OS certificado.

**Android:** APK instalável, Activity funcional, comunicação AION↔JNI, testes em emulador, AAB release validado.

**iOS:** app abre no simulador/dispositivo, bridge funcional, assinatura válida e bundle verificável em runner macOS.

**Kubernetes:** deploy em kind, readiness/liveness, 3 réplicas, graceful shutdown, logs e métricas, limites testados.

**Agentes:** Codex cria projeto, gera código, corrige erro real de compilação, testa, audita e empacota com aprovação explícita para ações sensíveis.

## 30. Backlog de ADRs adicionais

- ADR-0008: target registry, target triples e plugin ABI.
- ADR-0009: LLVM native + Wasm backend e estratégia de interoperabilidade.
- ADR-0010: stdlib async/network/TLS e modelo de concorrência.
- ADR-0011: dev server, watcher, bundler e política de HMR.
- ADR-0012: web UI runtime, DOM bindings e JS interop.
- ADR-0013: desktop UI (native vs WebView vs custom).
- ADR-0014: Android JNI bridge, UI e empacotamento.
- ADR-0015: iOS Swift/Obj-C bridge, assinatura e toolchain.
- ADR-0016: containers OCI, SBOM, assinatura e supply chain.
- ADR-0017: Kubernetes templates, probes, recursos e observabilidade.
- ADR-0018: package registry, lockfile e metadata AI-readable.
- ADR-0019: MCP permissions, isolamento e audit logs.
- ADR-0020: orquestrador, estados, retry, custo e aprovação.
- ADR-0021: release gate por target, conformance e certificação.
- ADR-0022: FFI, `unsafe`, ABI e política de bibliotecas nativas.
- ADR-0023: perfis de biblioteca, portabilidade e resolução de adaptadores.
- ADR-0024: representação de dados, serialização, Unicode e aritmética entre destinos.
- ADR-0025: projetos com vários produtos, cache e isolamento de artefatos.
- ADR-0026: contratos compartilhados de UI, estado e ciclo de vida.
- ADR-0027: qualificação de hosts, execução cruzada e certificação por arquitetura.

## 31. Primeira sequência de trabalho

Executar após aprovação, sem compromisso de prazo. Registrar cada tarefa, risco, evidência e pendência em `docs/roadmap.md`. Manter `README.md` com o estado atual, `AGENTS.md` com orientações para agentes e `docs/adr/README.md` como índice de decisões. Evitar duplicar o estado em arquivos concorrentes.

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


## 32. Prompt mestre atualizado para o Codex

```text
Read AI_NATIVE_CODEX_MASTER_PLAN_V2.md in full. Only implement after explicit
approval. Treat it as the project charter and long-term architecture.
Mission: build AION so one portable domain module can compile for servers,
browsers, desktop and mobile. Use the shared-cart acceptance tests in §17.5.
Keep the compiler independent of AI and platform SDKs in its frontend.
Provide a small core, explicit platform adapters, a typed IR,
extensible target backends, package ecosystem, MCP adapter and a dynamically routed nine-agent
development workflow. Long-term targets: native server, workers, OCI/Kubernetes,
Wasm/web with Vite-like development server, Windows/macOS/Linux desktop,
Android APK/AAB and iOS app/IPA. Do not conflate Vite, Node.js or Python with
native target formats. Respect OS SDK, ABI, signing and platform constraints.

First:
1. Inspect existing repository and report what is already implemented.
2. Follow the dependency-aware roadmap in §29 and identify
   architectural decisions that must be made now to avoid target lock-in.
3. Draft ADR-0001 through ADR-0009, marking unresolved choices as proposals.
4. Break M0 and the smallest M1 vertical slice into issues/tasks with objective
   acceptance criteria, files, tests and estimated risks.
5. Ask only genuinely blocking questions; record other assumptions in ADRs.

Then implement ONLY M0 plus the smallest verified M1 vertical slice:
- Cargo workspace, toolchain pin, CI, format/lint/test.
- aion CLI with `new` and `check --json` (minimum viable subset).
- lexer/parser, AST spans, basic diagnostics with stable error codes.
- compile-pass/compile-fail fixtures and schema tests.
- README, AGENTS.md, docs/architecture, ADRs and target roadmap.

Never report planned backends, HMR, Android/iOS packaging, MCP, agents,
memory safety or Kubernetes support as working until tested end-to-end.
Do not bypass gates or silently skip failing tests.
No secrets in code, logs or generated artifacts.
No publication, remote deployment, signing with user credentials, destructive
operations or paid services without explicit user approval.

At the end of every increment, provide:
- implemented vs planned features;
- changed files and architectural decisions;
- exact commands run and actual outcomes;
- passing/failing/skipped tests with reasons;
- known security gaps and platform limitations;
- next smallest task and its acceptance criteria.
```

## 33. Lista final de requisitos de produto

- [ ] Mesmo código de domínio compilado e testado em Linux, Windows, macOS, navegador, WASI, Android e iOS.
- [ ] Perfis de biblioteca e adaptadores de plataforma com verificação transitiva de compatibilidade.
- [ ] Um projeto com múltiplos produtos, entradas e artefatos isolados.
- [ ] Aplicação compartilhada da seção 17.5 com resultados equivalentes e evidências por ambiente.
- [ ] Processo de integração de novos destinos sem acoplamento do núcleo ao SO.

- [ ] Linguagem prioritariamente otimizada para agentes de IA.
- [ ] Compilador independente de modelos/serviços de IA.
- [ ] Segurança de memória e concorrência com semântica verificável.
- [ ] Bibliotecas externas versionadas, auditáveis e legíveis por máquinas.
- [ ] Toolchain e target registry extensíveis.
- [ ] CLI com `new`, `check`, `run`, `test`, `build`, `dev`, `package`, `doctor`.
- [ ] Back-end, APIs HTTP, workers, Linux/Windows/macOS.
- [ ] Docker/OCI multiarch, pods Kubernetes, métricas e probes.
- [ ] Wasm/web, componentes UI, dev server Vite-like, HMR seguro.
- [ ] Desktop com empacotamento e integração nativa.
- [ ] Android APK/AAB com bridge e lifecycle.
- [ ] iOS app/IPA com bridge, assinatura e requisitos Apple.
- [ ] MCP como adaptador da toolchain, não dependência de execução.
- [ ] Nove agentes especializados com seleção dinâmica, critérios de aceite, tentativas limitadas, persistência e auditoria.
- [ ] Testes de compilador, bibliotecas, integração, segurança, E2E e performance.
- [ ] Release gates por target, SBOM, provenance, assinatura e aprovação humana.
- [ ] Documentação honesta de maturidade, compatibilidade e limitações.

**Regra final:** o MVP deve ser pequeno, executável e comprovável. A arquitetura deve admitir todos os targets acima, mas nenhum deles deve ser declarado suportado antes de testes reais na plataforma correspondente.
