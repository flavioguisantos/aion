# 9. Containers, Kubernetes e operação

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

## Requisitos de runtime

- Targets Linux `x86_64` e `aarch64`, com libc/ABI documentadas; binário estático quando tecnicamente viável.
- Respeitar SIGTERM e período de graceful shutdown; health, readiness e startup probes configuráveis.
- Não rodar como root; root filesystem read-only quando possível; capabilities Linux mínimas; seccomp e políticas de rede no cluster.
- Logs stdout/stderr estruturados, métricas, tracing e propagation de contexto.
- Limites de memória/CPU testados em cgroups; concorrência/backpressure configuráveis.
- Imagens OCI mínimas, multi-stage, SBOM e assinatura em CI; não incluir toolchain no runtime.
- Manifests Deployment/Service/ConfigMap/Secret references/requests/limits/probes; sem segredos embutidos.
- Testes com Docker e cluster local (kind ou k3d) no pipeline apropriado.

## Teste end-to-end obrigatório do M4

E09 cobre os itens 1 e 2 em Linux x86_64 com o [adaptador HTTP](../../docs/adr/0010-http-lifecycle.md). E16 gera o [arquivo OCI local](../../docs/adr/0016-server-sbom.md#e16-local-image) do item 4 e testa o item 5 com Docker na CI Ubuntu. A execução padrão escuta em loopback.

E11 cobre a entrega repetida do M4 pelo [worker de cotação](../../docs/adr/0030-local-worker.md) em Linux GNU x86_64. Um processo por entrega, recibos privados locais, sem fila distribuída. O SIGTERM interrompe o worker e permite reenvio pelo chamador. A drenagem HTTP permanece independente.

E12 cobre parte do item 3 com [auditoria local](../../docs/adr/0031-server-audit.md) de dependências e permissões. O [relatório JSON](../../schemas/server-audit.schema.json) inclui hashes e licenças declaradas. E14 acrescenta [consulta OSV](../../docs/adr/0033-server-advisories.md) das dependências externas do servidor na CLI e CI Linux.

E15 cobre o inventário de dependências do servidor do item 7. A CI Ubuntu valida o [SBOM CycloneDX](../../docs/adr/0016-server-sbom.md) e guarda o arquivo, lock e relatório de build do exemplo por 14 dias. Inventário da imagem OCI, análise, assinatura e proveniência permanecem pendentes.

E13 acrescenta [testes pela CLI](../../docs/adr/0032-server-tests.md) das sondas HTTP, rota do carrinho e SIGTERM em Linux GNU x86_64. O [relatório](../../schemas/server-test.schema.json) identifica o executável temporário e o lock. E16 testa a imagem em Docker na CI. E17 estende o servidor, o worker e a imagem a [Linux GNU ARM64 nativo](../../docs/adr/0027-linux-server-targets.md).

E18 reúne as imagens Linux amd64 e arm64 em um [layout OCI local](../../docs/adr/0027-linux-server-targets.md#e18-local-multi-platform-index). Cada descritor identifica a plataforma e referencia o manifesto original pelo digest e tamanho.

E19 implementa o [pacote Kubernetes local](../../docs/adr/0017-local-kubernetes.md) do item 6. O teste em kind cobre três réplicas, sondas, tráfego pelo Service, limites no cgroup e logs do encerramento.

E20 adiciona [métricas HTTP por réplica](../../docs/adr/0017-local-kubernetes.md#application-metrics), com um listener loopback habilitado pelo manifesto. A prova em kind compara os contadores antes e depois de tráfego controlado no carrinho.

1. Codex cria projeto `hello-api` com `--template server`.
2. Linguagem compila serviço mínimo que escuta HTTP (quando biblioteca de rede estiver disponível).
3. CLI executa checks, testes e auditoria.
4. Toolchain gera imagem OCI sem compilador no runtime.
5. Container inicia sem root, responde `/healthz` e encerra corretamente ao receber SIGTERM.
6. Pod Kubernetes sobe em cluster local, readiness passa, logs são coletados e limites são respeitados.
7. Pipeline guarda hashes, SBOM e relatório JSON. Não declarar essa etapa concluída antes de implementar rede/HTTP e infraestrutura correspondente.
