# 29. Roadmap expandido e dependências

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

Antes de executar cada tarefa, aplicar [D13 e as recomendações para M4–M11](../MODELOS.md). O controle identifica a próxima entrega.

**M0.1** integra o M0. Antes de fechar a gramática v0, concluir a [pesquisa comparativa](../design/LANGUAGE_RESEARCH.md) e registrar as escolhas em [controle](../CONTROLE.md). A pesquisa pode ocorrer durante o planejamento.

Os números identificam entregas. A coluna de dependências determina a ordem. M4, M6, M8, M9 e M10 compartilham M3 e podem evoluir separadamente quando os contratos usados estiverem estáveis. Priorizar M4 e M6 para demonstrar uma aplicação completa. M5 consome a toolchain e não bloqueia a linguagem.

| Marco | Entrega e aceite mínimo | Depende de |
|---|---|---|
| M0 | Concluir M0.1 antes de fixar a gramática. Workspace Rust versionado, CI verde, escopo, ADRs 0001–0009, modelo de ameaças, schemas, gramática e CLI inicial | — |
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

### Aceite experimental de M3 em 2026-12-20

| Critério | Evidência |
|---|---|
| Posse, empréstimos, efeitos e uso após movimento | [Testes do verificador](../../crates/aion-syntax/tests/m3.rs) e [liberação determinística](../../docs/adr/0003-memory.md) |
| Biblioteca e adaptadores | [Carrinho](../../examples/shared-cart/README.md) com 12 vetores e três erros distintos em Linux e WASI |
| Pacotes locais, lockfile e imports incompatíveis | [Testes da CLI](../../crates/aion-cli/tests/cli.rs) com alterações, ciclos e dependência exclusiva de servidor |
| Builds reproduzíveis e bloqueio com falha | [Validação de candidatos](../../tests/release_gate.py) e [limites da reprodução](../../docs/adr/0021-release-gate.md) |

O aceite cobre o subconjunto experimental. O emissor de recursos exige um módulo único e um host Rust. A geração de candidatos continua limitada ao subconjunto escalar. Nenhum destino recebeu certificação.

### Aceite experimental de M4 em 2026-12-20

| Critério | Evidência |
|---|---|
| API de cotação, preço calculado pelo servidor e entrega repetida | [Contrato da API](../../docs/adr/0024-cart-contract.md) e [worker com reenvio idempotente](../../docs/adr/0030-local-worker.md) |
| Servidor Linux amd64/arm64, OCI individual e índice local | [ADRs de alvos e OCI](../../docs/adr/0027-linux-server-targets.md), testes Docker nas duas arquiteturas e job de composição |
| kind, três réplicas, sondas, limites, logs, SIGTERM e métricas | [Pacote Kubernetes](../../docs/adr/0017-local-kubernetes.md) e [evidência da CI](https://github.com/flavioguisantos/aion/actions/runs/50706344270/artifacts/17398691401) |
| Auditoria, SBOM e relatórios | [Auditoria](../../docs/adr/0031-server-audit.md), [SBOM e OCI](../../docs/adr/0016-server-sbom.md) e artefatos da [CI](https://github.com/flavioguisantos/aion/actions/runs/50706344270) |

O aceite de cluster cobre kind amd64. Permanecem pendentes kind ARM64, verificação de isolamento por NetworkPolicy, integração de ConfigMap/Secret, infraestrutura de coleta, OpenTelemetry, testes sob carga e assinatura de imagens. M5 começa pelo adaptador MCP stdio.

### Demonstração manual de M5 (E33)

A [prova com `hello-api`](../../README.md#run-the-manual-workflow-with-hello-api) registra uma falha real da sonda de saúde, impede o início de QA enquanto o papel Desenvolvedor está em falha, recupera esse papel e associa as evidências de check, teste e auditoria ao fluxo. O relatório é consultado por CLI e MCP. Os cinco papéis são acompanhados manualmente e a seleção dos nove é verificada no planejamento. O aceite de M5 ainda depende da execução coordenada dos papéis, dos limites de execução e da aprovação de ações externas.

### Contrato, admissão e reserva para execução isolada de M5 (E34–E41)

A [ADR-0042](../../docs/adr/0042-workflow-execution.md) propõe limites e testes de isolamento, interrupção e recuperação. A E35 cobre a admissão em memória com entradas sintéticas. A E36 define a proposta de [reserva durável e recuperação dos registros do supervisor](../../docs/adr/0043-workflow-reservation.md).

A E37 modela a reserva e a recuperação em memória e exercita a matriz de falhas com dados sintéticos. A E38 define o [protocolo de prova isolada de persistência e cercamento](../../docs/adr/0044-supervisor-storage-proof.md). A E39 exercita a publicação e a retomada com escritores sintéticos em processos Linux independentes, com o kernel e o dispositivo preservados. A E40 prepara a calibração do corte e os critérios de recuperação com um [modelo sintético de perda de estado volátil](../../tests/supervisor_powercut.py). A E41 calibra o dispositivo NBD e exercita [dois casos de recuperação em guest ext4 descartável](../../docs/adr/0044-supervisor-storage-proof.md#disposable-ext4-guest-trial-e41). A qualificação ainda exige os dois desfechos de publicação incerta, o replay integral e a matriz restante. Cada ambiente precisará demonstrar a durabilidade e os controles de isolamento antes de permitir execução. M5 continua parcial.

## 29.1 Critérios de aceite adicionais

**Web:** página real carregada em navegador, evento de clique, fetch para API, build de produção, fallback de reload e testes E2E.

**Desktop:** abrir janela, renderizar componente, usar recurso do SO, gerar executável e instalar em cada OS certificado.

**Android:** APK instalável, Activity funcional, comunicação AION↔JNI, testes em emulador, AAB release validado.

**iOS:** app abre no simulador/dispositivo, bridge funcional, assinatura válida e bundle verificável em runner macOS.

**Kubernetes:** deploy em kind, readiness/liveness, 3 réplicas, graceful shutdown, logs e métricas, limites testados.

**Agentes:** Codex cria projeto, gera código, corrige erro real de compilação, testa, audita e empacota com aprovação explícita para ações sensíveis.
