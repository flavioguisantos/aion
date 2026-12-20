# ADR-0017 — Local Kubernetes server bundle

Status — Experimental M4 subset, E19–E20.

## Packaging

Run `aion package kubernetes [DIR] --product server --arch amd64|arm64 [--json]` on a reviewed project in an isolated native Linux GNU environment. Use the [OCI build prerequisites](0016-server-sbom.md#e16-local-image). Add `pod_ipv4 = true` under `[capabilities.server]` and regenerate the lock. Keep the configured loopback port free while packaging. Pod mode requires a fixed port from 1024 to 65535. Missing capability or an invalid capability value returns E-CAPABILITY-001.

The build reuses the native static OCI image pipeline and its loopback smoke checks. The output directory contains `image.tar`, `sbom.cdx.json`, `report.json`, `kubernetes.json` and `kubernetes-report.json`. The [bundle report](../../schemas/server-kubernetes.schema.json) is version 1.0 and matches the CLI JSON. It identifies the manifest relative to DIR, records the SHA-256 of its exact bytes and embeds the [OCI report](../../schemas/server-oci.schema.json). The manifest references the archive's local tag with `imagePullPolicy: Never`. Packaging only writes local files.

## Pod contract

The default invocation binds to the declared loopback address. A binary built with the lock-covered capability accepts `--pod`. The generated Deployment passes that flag and injects its IPv4 address into `AION_POD_IP` via the [Downward API](https://kubernetes.io/docs/concepts/workloads/pods/downward-api/). Startup fails on a missing or invalid address, including wildcard, loopback, multicast and limited broadcast. The runtime binds the specified address on the locked port. Worker invocation and local receipt storage follow the [worker contract](0030-local-worker.md).

The Kubernetes JSON List defines one `aion-server` bundle per dedicated namespace. Its Deployment starts three replicas on matching Linux nodes. A ClusterIP Service exposes the configured port within the cluster, and kubelet HTTP startup, readiness and liveness probes use the configured paths. The Pod termination budget rounds the application's shutdown grace up to seconds and adds five seconds for runtime overhead.

The container runs as UID and GID 65532 with a read-only root filesystem, dropped Linux capabilities, disabled privilege escalation and the RuntimeDefault seccomp profile. The dedicated service account has no RBAC bindings or mounted token. The NetworkPolicy permits TCP traffic to the server port from the same namespace and denies egress where enforced by the CNI. Traffic from the Pod's node follows [Kubernetes NetworkPolicy semantics](https://kubernetes.io/docs/concepts/services-networking/network-policies/).

| Resource | Request | Limit |
|---|---:|---:|
| CPU | 25m | 100m |
| Memory | 16 MiB | 64 MiB |

## Application metrics

Add `metrics_listen = "127.0.0.1:9100"` under `[capabilities.server]` to enable metrics and regenerate `aion.lock`. The port must be fixed, between 1024 and 65535, and distinct from the application port. Both ports must be available when starting the server or packaging it. `aion audit` reports the declared metrics listener when enabled. Projects that omit the capability keep their existing listener and lock format.

The separate listener serves `GET /metrics` in the [Prometheus text exposition format 0.0.4](https://prometheus.io/docs/instrumenting/exposition_formats/). It accepts one HTTP connection at a time with a five-second connection deadline. SIGTERM and SIGINT close the listener and cancel any scrape before draining the application listener.

| Metric | Meaning |
|---|---|
| `aion_http_responses_total{status_class="…"}` | Responses produced by the application handler, grouped into five fixed classes from `1xx` through `5xx`. Requests to the configured probe paths and protocol errors handled before dispatch are excluded. |
| `aion_http_active_connections` | TCP connections currently handled by the application listener, including probe connections. |

Metrics are per process and reset at restart. The six series contain no request paths, payloads, client addresses or identifiers. Scrapes do not affect either metric.

The metrics listener binds to `127.0.0.1` in local and Pod modes. In a cluster, a sidecar or authorized diagnostic running in the [same Pod network namespace](https://kubernetes.io/docs/concepts/workloads/pods/#pod-networking) can scrape it. The bundle creates no collector or metrics port on the Service and grants no additional NetworkPolicy access.

## Evidence and scope

The [CI test](../../tests/kubernetes.py) creates a disposable amd64 cluster with [kind v0.31.0](https://github.com/kubernetes-sigs/kind/releases/tag/v0.31.0) and the pinned Kubernetes v1.35.0 node image. It imports the OCI archive, submits the generated objects to strict server-side validation, rolls out under the Restricted Pod Security policy and checks three ready endpoints, Service traffic from the kind node and the per-container cgroup v2 CPU and memory settings. It scrapes each replica from its network namespace before and after two successful cart quotes and one 404, checks the exact response deltas and checks that the Pod IPv4 refuses connections to the metrics port. Scaling to zero tests kubelet-driven SIGTERM, clean exit and structured lifecycle logs from every replica. CI retains the manifest, reports, SBOM, raw metric snapshots and deltas in the `kubernetes-e20` artifact.

IPv6, Kubernetes ARM64 runtime testing, NetworkPolicy traffic testing, ConfigMap/Secret integration, PDB/HPA, metrics collection infrastructure, OpenTelemetry, tracing and resource behavior under load remain open. The server configuration for this experiment is compiled into the image. Resource settings are fixed defaults for the local proof.
