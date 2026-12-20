# ADR-0010 — HTTP adapter and lifecycle

Status — E09 experimental subset on Linux x86_64 GNU

## Contract

This baseline covers the probe-only server. [ADR-0024](0024-cart-contract.md) extends it with a pricing dependency and request bodies on a separate POST route for cart-server.

The [template](../../templates/server/src/main.aion) supplies a public, pure `health() -> bool` function. The [runtime](../../crates/aion-server/src/lib.rs) owns the HTTP/1 socket. It invokes the compiled AION handler for each health or readiness request. There are no AION network intrinsics yet.

| Default GET path | Result |
|---|---|
| /healthz | 200 on true, 503 on false or AION evaluation error |
| /readyz | Same decision while accepting connections |
| /startupz | 200 once the listener is available |

Responses are JSON with no-store caching. Success returns `{"status":"ok"}` and failure returns `{"status":"unavailable"}`. Unknown paths return 404. Unsupported methods on known paths return 405 with Allow GET. An HTTP connection handles one request. The adapter ignores the query string and does not process request bodies.

## Decisions

[ADR-0017](0017-local-kubernetes.md) adds an opt-in Pod IPv4 listener alongside the original loopback invocation described here.

Use Hyper with a single-threaded Tokio runtime instead of implementing an HTTP parser in the compiler. The separate Rust workspace has its own lockfile. The CLI embeds its sources and compiles a checked single AION module with Cargo offline in a private temporary directory. A 180-second build timeout applies. The server requires a std project with no AION dependencies, the Linux target, an exact project lock at build time and a single explicit loopback address. Port zero requests an ephemeral port. No wildcard address, environment override or automatic fallback is accepted.

The three distinct paths must be one segment of 1–63 ASCII letters, digits, underscores or hyphens. The connection limit is 1–256 (default 32). The accept loop pauses at capacity. Each connection has a five-second timeout, a 32-header limit and a 16 KiB HTTP buffer limit. The grace period is 1–30000 ms (default 2000).

The process checks its effective UID via /proc/self/status and refuses root. After registering signal handlers and binding, it logs a JSON listening event with the actual address. SIGTERM or SIGINT closes the listener, logs draining and waits for active connections. At the deadline it cancels remaining tasks and logs drain_timeout. Successful termination logs stopped and exits zero. Startup errors emit server_error on stderr and exit one.

## Evidence and limits

The [integration test](../../tests/server_http.py) builds both templates, exercises changed AION logic, checks reports and probes, tests an occupied port and verifies clean and timed shutdown. The isolated WSL command is `wsl.exe -d AION-Ubuntu-24.04 -u aionci --exec python3 tests/ci-wsl.py --m4`.

Only use reviewed code on a private host with trusted Cargo configuration and toolchain. This adapter does not provide TLS, authentication, general routing, a release profile, ARM64 support, containers or a sandbox. The host callback interface is experimental and has no stable foreign ABI.
