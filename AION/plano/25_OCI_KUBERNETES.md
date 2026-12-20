# 25. OCI, Docker, pods e Kubernetes: especificação de primeira classe

[Índice](../README.md) · [Memória](../MEMORIA.md) · Planejamento

## 25.1 Compilação e imagem

**E18 · próxima tarefa** — [GPT-6.2 Sol, raciocínio médio](../MODELOS.md#primeira-aplicação). Combinar as duas plataformas em um índice OCI local e verificar os descritores, sem publicar imagens.

E16 implementa o [empacotamento local](../../docs/adr/0016-server-sbom.md#e16-local-image) em Linux GNU x86_64. A CLI gera diretamente uma camada com o binário estático e separa a compilação da imagem final. E17 adiciona [ARM64 nativo](../../docs/adr/0027-linux-server-targets.md) com uma imagem por arquitetura. Índice conjunto, Dockerfile multi-stage, assinatura e análise da imagem permanecem pendentes.

- Linux `amd64` e `arm64`, cross-build quando toolchain suportar.
- Multi-stage Dockerfile, binário minimizado, dependências runtime declaradas.
- `scratch` somente quando binário e certificados/configurações permitirem; caso contrário distroless.
- Usuário não root, filesystem somente leitura, diretório temporário explícito, sem package manager na imagem final.
- SBOM CycloneDX/SPDX, proveniência, hashes, assinatura de imagem, scanning e política de bloqueio por severidade configurada.
- OCI manifest list para multiarch, build determinístico e `SOURCE_DATE_EPOCH` quando aplicável.
- Base images por digest, não apenas tag mutável.

## 25.2 Kubernetes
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
