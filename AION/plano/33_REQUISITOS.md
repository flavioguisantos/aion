# 33. Lista final de requisitos de produto

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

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
