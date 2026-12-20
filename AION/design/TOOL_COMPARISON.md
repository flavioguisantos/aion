# P04 · Ferramentas e ecossistemas

[Pesquisa](LANGUAGE_RESEARCH.md) · [Matriz](FEATURE_COMPARISON_MATRIX.md) · Consulta em 2026-12-19

Cada link identifica a fonte da observação. As propostas são hipóteses para a AION. Os testes descritos ainda não foram executados. Versões de referência incluem Prisma v6, RSpec 3.7 e MCP 2025-11-25. Revisar versões e fixar revisões das páginas móveis antes de adotar uma dependência.

## T01 · Aplicações

**M3–M4 · Adaptar** — Gerar um projeto mínimo e um plano de migração explícito. Serviço sem banco não deve puxar driver nem executar migração. Uma reversão estrutural não recupera dados perdidos.

**Teste proposto** — Criar serviço com e sem persistência. Contar ajustes manuais e validar migração interrompida em banco descartável, incluindo restauração.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [Rails](https://guides.rubyonrails.org/active_record_migrations.html) | Migrações com operações de avanço e reversão. | Aproveitar convenções de diretórios e exigir declaração de irreversibilidade. |
| [Django](https://docs.djangoproject.com/en/dev/topics/migrations/) | Migrações descrevem operações e dependências. | Ordenar etapas por dependências e diagnosticar ciclos. |
| [Laravel](https://api.laravel.com/docs/master/Illuminate/Database/Migrations/Migrator.html) | O migrador registra lotes e oferece reversão. | Associar lote a relatório de mudança e permitir simulação antes de aplicar. |
| [Spring Boot](https://docs.spring.io/spring-boot/reference/using/auto-configuration.html) | Configuração automática condicionada aos componentes disponíveis. | Exibir a origem de cada escolha e priorizar configuração explícita. |

## T02 · APIs e eventos

**M4–M7 · Adaptar** — Usar o contrato de L43 para mensagens e separar transporte, estado e efeito de negócio. Reconexão pode reenviar uma compra.

**Teste proposto** — Desconectar após gravar o pedido. Reconectar duas vezes, confirmar total de 375 e apenas uma gravação. Comparar schema com o cliente gerado.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [FastAPI](https://fastapi.tiangolo.com/features/) | Modelos alimentam a descrição OpenAPI e a documentação. | Publicar internamente o contrato utilizado pelo validador. |
| [Phoenix](https://phoenix.hexdocs.pm/channels.html) | Canais organizam comunicação por tópicos e exigem recuperação da inscrição após falha. | Definir identidade de sessão e política de reinscrição. |
| [LiveView](https://phoenix-live-view.hexdocs.pm/Phoenix.LiveView.html) | A montagem e a reconexão fazem parte do ciclo da interface conectada. | Preservar rascunho local e evitar efeitos de escrita na montagem. |

## T03 · Web

**M6–M7 · Experimentar** — Comparar atualização completa e granular sob o mesmo modelo de L28. Manter recarga completa para mudança de contrato.

**Teste proposto** — Editar quantidade e depois alterar o tipo do estado durante desenvolvimento. Medir latência e atualizações. Exigir recarga segura para estado incompatível.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [Svelte](https://svelte.dev/docs/svelte/overview) | O compilador transforma componentes em JavaScript. | Avaliar geração de renderizadores no build e tamanho inicial. |
| [React](https://react.dev/learn/render-and-commit) | A renderização calcula a interface e o commit aplica mudanças. | Separar cálculo puro de efeitos observáveis. |
| [SolidJS](https://docs.solidjs.com/concepts/reactivity/) | Dependências reativas permitem atualizações granulares. | Medir custo de rastrear dependências e de removê-las ao desmontar. |
| [Vite](https://vite.dev/guide/api-hmr) | A invalidação de um módulo pode propagar-se aos importadores. | Permitir atualização parcial apenas com fronteiras compatíveis. |

## T04 · UI

**M6–M10 · Adaptar** — Centralizar estado e ações com adaptadores locais conforme L07, L17 e L28. Uma árvore visual igual pode produzir acessibilidade diferente.

**Teste proposto** — Rejeitar quantidade negativa em navegador e dispositivo. Verificar valor anterior, foco, rótulo e anúncio do erro. Repetir após rotação.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [Flutter](https://docs.flutter.dev/ui/accessibility/accessibility-testing) | Testes de acessibilidade inspecionam a semântica exposta aos usuários. | Definir critérios verificáveis por leitor de tela além de snapshots. |
| [Jetpack Compose](https://developer.android.com/codelabs/jetpack-compose-state) | Elevar o estado ao chamador torna componentes controláveis. | Receber valor e ação de alteração sem duplicar estado de negócio. |
| [SwiftUI](https://developer.apple.com/documentation/swiftui/binding) | Binding liga uma propriedade à fonte do valor mantida em outro local. | Adaptar alterações nativas para mensagens validadas. |

## T05 · Toolchain

**M1–M3 · Adaptar** — Uma CLI comum deve aplicar contratos iguais de dependências e permissões. Um processo compartilhado pode contaminar testes consecutivos.

**Teste proposto** — Rodar com cache aquecido sem rede, introduzir divergência no lockfile e testar leitura sem permissão. Inverter ordem dos testes e comparar resultados.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [Cargo](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html) | A opção de resolução travada exige manter as dependências fixadas. | Separar resolução de atualização explícita. |
| [Bun](https://bun.sh/docs/test) | O executor de testes é integrado e oferece ciclo de preparação e limpeza. | Oferecer um comando único e isolar projetos não confiáveis. |
| [Deno](https://docs.deno.com/runtime/reference/permissions/) | Permissões de execução distinguem recursos como leitura e rede. | Negar por padrão e informar o recurso necessário em acordo com L27. |

## T06 · Dados e operação

**M3–M4 · Adaptar** — Compartilhar um plano de mudança verificável entre construção e implantação. Tipos gerados podem ficar obsoletos e versões fixas não eliminam variação do ambiente.

**Teste proposto** — Mudar uma coluna depois da geração, rejeitar cliente antigo e invalidar o plano aprovado. Repetir o build em diretórios limpos e comparar hashes.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [Prisma](https://www.prisma.io/docs/orm/v6/prisma-client/type-safety) | O cliente gerado fornece consultas tipadas. | Vincular a geração ao hash do schema e reutilizar a representação de L10/L19. |
| [Terraform](https://developer.hashicorp.com/terraform/tutorials/cli/plan) | Um plano salvo permite separar revisão e aplicação. | Vincular aprovação ao artefato exato e proteger dados contidos no plano. |
| [Nix](https://nix.dev/tutorials/first-steps/towards-reproducibility-pinning-nixpkgs) | Fixar a revisão do conjunto de pacotes controla uma fonte de variação. | Registrar também compilador, SDK, ferramentas de sistema e entradas de build. |

## T07 · Qualidade e agentes

**M3–M5 · Adaptar** — Manter testes executáveis, coordenação e permissão em camadas separadas. Aprovar o desenho não concede permissão de publicação.

**Teste proposto** — Induzir falha no teste do pedido. Confirmar retorno ao responsável e retomada com as mesmas evidências. Bloquear publicação sem aprovação válida.

| Fonte | Observação | Aplicação candidata |
|---|---|---|
| [RSpec](https://rspec.info/documentation/3.7/rspec-core/RSpec/Core/DSL.html) | O DSL agrupa exemplos de comportamento. | Identificar cada cenário de aceite sem adicionar palavras reservadas à linguagem. |
| [AI-DLC](https://github.com/awslabs/aidlc-workflows/blob/main/docs/reference/03-orchestrator.md) | O fluxo organiza o trabalho em etapas com revisão e artefatos. | Adaptar a seleção dos nove papéis da AION à tarefa, com limites e registro das dispensas. |
| [MCP](https://modelcontextprotocol.io/specification/2025-11-25/server/tools) | O protocolo descreve ferramentas e prevê controle de uso pelo cliente. | Aplicar autorização local antes de toda operação sensível e registrar o consentimento. |
