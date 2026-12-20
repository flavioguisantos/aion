# 20. Projeto e manifesto unificados

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

E05 implementa o [subconjunto local](../../docs/adr/0007-package-integrity.md) para CLI e bibliotecas, com um produto por pacote. E09 inclui [servidor de desenvolvimento](../../templates/server/aion.toml) para Linux x86_64 com escuta local explícita e sondas configuráveis. O exemplo fullstack abaixo continua proposto.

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

## 20.1 Estrutura recomendada de monorepo

```text
/
  AGENTS.md
  AION/                          # active planning documents
  AI_NATIVE_CODEX_MASTER_PLAN_V2.md # historical snapshot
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
