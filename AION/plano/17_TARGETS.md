# 17. Matriz de plataformas, runtimes e produtos

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

AION é **uma linguagem**, não um substituto binário para os ecossistemas existentes. O objetivo é permitir reimplementar aplicações típicas dessas plataformas, não executar pacotes npm, wheels Python, JARs ou binários Swift/Kotlin automaticamente.

Distinguir **host** (onde a ferramenta roda), **produto** (o que se constrói), **target** (onde o código roda) e **pacote** (como se distribui). Uma imagem OCI contém um binário para determinado target. Um projeto full-stack produz vários artefatos. Cada linha abaixo expressa intenção de suporte.

E17 cobre experimentalmente [servidores Linux GNU nativos](../../docs/adr/0027-linux-server-targets.md) nas duas arquiteturas. A geração de CLI release continua limitada à matriz anterior.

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

## 17.1 Contrato de target

Cada target implementa interface versionada com:
- `target_id`, `target_triple`, `host_constraints`, `sdk_requirements`, `toolchain_version`;
- `capabilities_supported`, `runtime_abi`, `ffi_abi`, `link_strategy`;
- `compile`, `link`, `package`, `sign` (quando aplicável), `test`, `run`, `debug`;
- `artifact_manifest`, `minimum_os_version`, `architecture`, `feature_flags`;
- erros tipados para SDK ausente, target incompatível e recurso não suportado.

Cada operação declara se é aplicável, quais ferramentas requer e como falha. Validar o ambiente antes de gerar código. Validar efeitos e compatibilidade após a análise semântica, antes de chamar o backend.

## 17.2 Núcleo portátil, biblioteca padrão e adaptadores

E06 implementa [perfis e adaptadores experimentais](../../docs/adr/0023-library-profiles.md) no [carrinho](../../examples/shared-cart/README.md). O identificador concreto de WASI Preview 1 é `wasm32-wasip1`. As APIs completas abaixo continuam planejadas.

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

## 17.3 Resolução e compilação por destino

1. Resolver produto, ponto de entrada, targets e perfil. Se houver ambiguidade, listar escolhas válidas. `--all-targets` seleciona apenas os pares declarados para os produtos solicitados.
2. Construir o grafo transitivo por par. Rejeitar ciclos proibidos, bibliotecas incompatíveis, imports de servidor no cliente e implementações ausentes ou ambíguas. Mostrar a cadeia de imports no diagnóstico.
3. Comparar efeitos requeridos com recursos do target e permissões concedidas ao produto. Dependências não ampliam permissões. Gerar uma lista mínima para o ambiente de execução e verificar sua aplicação quando possível.
4. Reutilizar apenas análises independentes de plataforma. Especializar layout, chamadas, instruções e runtime depois da IR comum. Isolar saídas em `out/<produto>/<target>/<perfil>/`.
5. Incluir na chave de cache os hashes das fontes e dependências, edição, opções, produto, target, ABI, versões do compilador, runtime, SDK e linker. Testar invalidação ao trocar arquitetura e permissões. Não guardar segredos em cache.
6. Emitir manifesto por artefato e resumo da matriz, incluindo falhas e etapas não executadas. Comando agregado falha se qualquer par solicitado falhar. Permitir inspecionar êxitos individuais sem publicar automaticamente.

## 17.4 Adição de um novo target

Registrar por ADR o caso de uso, mantenedor, restrições de distribuição, formato, ABI, orçamento de recursos e infraestrutura de teste. Entregar descritor validado por schema, biblioteca disponível, adaptador de runtime, integração de build e exemplo mínimo. Reutilizar backend existente quando compatível. Uma extensão não deve carregar código arbitrário no processo do compilador por padrão.

A suíte mínima testa compilação limpa, execução de referência, erro por recurso ausente, pacote inválido e comportamento em versão incompatível do SDK. Para edge, testar cotas e inicialização. Para embarcados, documentar inicialização, mapa de memória, alocação, interrupções e recuperação de falha. Exigir evidência em hardware para declarar suporte à placa.

## 17.5 Aplicação de referência multiplataforma

E10 implementa a [cotação HTTP local](../../docs/adr/0024-cart-contract.md) com [vetores versionados](../../examples/shared-cart/server/vectors.json). Preço enviado pelo cliente resulta em HTTP 400 e total divergente em 409. O catálogo de exemplo é estático e não há persistência.

Construir `examples/shared-cart/` progressivamente. Um módulo AION puro calcula o total de um pedido em centavos, aplica limites e rejeita entradas inválidas. Transportes e interfaces vivem fora do módulo. Usar inteiros de largura definida e aritmética verificada.

| Etapa | Demonstração | Evidência |
|---|---|---|
| M2 | Mesma função em Linux e WASI | 3 unidades a 125 centavos resultam em 375 nos dois ambientes |
| M3 | Biblioteca local compartilhada | Quantidade negativa, valor inválido e overflow retornam erros distintos e estáveis |
| M4 | API recalcula o pedido com preços do servidor | Total adulterado pelo cliente é rejeitado ou ignorado conforme contrato |
| M6–M7 | Navegador calcula prévia local e envia pedido à API | Testes de evento, serialização, falha de rede e reconciliação |
| M8–M10 | Clientes desktop, Android e iOS usam a mesma biblioteca | Alterar quantidade, restaurar estado e exibir resultado em cada ambiente |

Manter vetores de entrada e saída versionados, incluindo zero, limites e Unicode nos dados de transporte. Conferir o hash das fontes compartilhadas e comparar resultados normalizados em cada destino. Um teste deve introduzir uma dependência exclusiva de servidor no cliente e comprovar a rejeição antes do empacotamento. A demonstração integrada depende da API de M4. Os testes locais do domínio devem funcionar sem ela.
