# 25. OCI, Docker, pods e Kubernetes: especificação de primeira classe

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

## 25.1 Compilação e imagem

E16 implementa o [empacotamento local](../../docs/adr/0016-server-sbom.md#e16-local-image) em Linux GNU x86_64. A CLI gera diretamente uma camada com o binário estático e separa a compilação da imagem final. E17 adiciona [ARM64 nativo](../../docs/adr/0027-linux-server-targets.md) com uma imagem por arquitetura.

E18 compõe um [índice OCI local](../../docs/adr/0027-linux-server-targets.md#e18-local-multi-platform-index) para as duas plataformas a partir dos arquivos da E17. Dockerfile multi-stage, assinatura e análise da imagem permanecem pendentes.

- Linux `amd64` e `arm64`, cross-build quando toolchain suportar.
- Multi-stage Dockerfile, binário minimizado, dependências runtime declaradas.
- `scratch` somente quando binário e certificados/configurações permitirem; caso contrário distroless.
- Usuário não root, filesystem somente leitura, diretório temporário explícito, sem package manager na imagem final.
- SBOM CycloneDX/SPDX, proveniência, hashes, assinatura de imagem, scanning e política de bloqueio por severidade configurada.
- OCI manifest list para multiarch, build determinístico e `SOURCE_DATE_EPOCH` quando aplicável.
- Base images por digest, não apenas tag mutável.

## 25.2 Kubernetes

E19 implementa o [pacote local experimental](../../docs/adr/0017-local-kubernetes.md) com Deployment, Service ClusterIP, ServiceAccount e NetworkPolicy. O servidor em modo Pod escuta no seu IPv4, com autorização explícita no manifesto AION. O cluster kind descartável da CI verifica as réplicas, os limites e o encerramento.

E20 expõe [métricas de aplicação](../../docs/adr/0017-local-kubernetes.md#application-metrics) em formato Prometheus no loopback de cada Pod. A prova lê as métricas pelo namespace de rede do Pod e conserva amostras antes e depois do tráfego.

Templates gerados com:
- Deployment, Service, ConfigMap, Secret **referenciado** (não valor secreto em YAML);
- requests/limits CPU/RAM, liveness/readiness/startup probes;
- securityContext: `runAsNonRoot`, `allowPrivilegeEscalation: false`, capabilities drop, seccomp;
- PodDisruptionBudget/HPA opcionais conforme requisitos e métricas;
- graceful shutdown ao receber SIGTERM, timeout e draining de conexões;
- observabilidade OpenTelemetry, métricas, logs JSON, trace/correlation IDs;
- NetworkPolicy e service account com menor privilégio quando cluster suportar;
- testes com kind/k3d em CI e validação de manifestos/schema.

## 25.3 Perfil de recursos e performance
- Benchmark `hello-api`: cold start, p50/p95/p99, throughput, CPU, RSS, pico de RAM e tamanho da imagem.
- Comparar contra implementações equivalentes em Go/Rust/Java/Python com mesmas rotas, payloads, hardware e condições.
- Testar limites de memória sob carga, OOMKill, escalonamento, SIGTERM e reinício.
- Definir SLOs por aplicação; não prometer `512MiB` sem testes de carga adequados.
- Capturar perfis de CPU/memória e regressões no CI com limites de ruído.

## 25.4 Exemplo de pipeline gerado
```text
source -> aion check -> aion test -> audit -> aion build --target linux-x86_64
-> package OCI -> scan/SBOM/sign -> validate K8s manifests
-> integration tests on kind -> release approval -> registry/deploy
```
Publicação e deploy requerem aprovação humana explícita e credenciais injetadas com segurança.
