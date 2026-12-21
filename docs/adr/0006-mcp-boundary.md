# ADR-0006 — MCP boundary

Status — Accepted for the experimental read-only adapter (E21)

## Decision

Launch `aion mcp serve --transport stdio` as a local subprocess. The only advertised capability is tools. The adapter uses the existing JSON library and the CLI's compiled target data. No workspace, environment credentials, subprocesses, network, shell, compiler execution, package resolution or agents are exposed. Remote service and workspace access require separate permissions and controls. For example, inspecting projects would need an authorized root and safe handling of links, special files and dependency paths.

| Tool | Arguments | Result |
| --- | --- | --- |
| `language.spec` | Empty | Bundled [specification](../language/spec.md) as Markdown with LF line endings |
| `target.list` | Empty | Object with a `targets` array of experimental build IDs |
| `target.inspect` | `target` from that list | [Target descriptor](../../schemas/target.schema.json) with host constraints, SDK requirements and supported capabilities |

The target catalog describes experimental builds independently of installed tools. Linux descriptors cover native GNU servers. The WASI descriptor covers the scalar CLI release gate on Linux x86_64. A listed capability grants no permissions. Target results carry both structured content and its JSON text. Tools advertise closed JSON Schema 2020-12 input objects and read-only, closed-world hints. The implementation independently validates arguments. Unknown tools and malformed calls return `-32602`. Invalid inputs to a known tool return a text result with `isError: true`, without reflecting arguments.

## Protocol

- [MCP 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) uses per-request `params._meta`. Supply `io.modelcontextprotocol/protocolVersion` and an object for `io.modelcontextprotocol/clientCapabilities`. Client identity is optional. [Discovery](https://modelcontextprotocol.io/specification/2026-07-28/server/discover) via `server/discover` is optional for clients. Direct `tools/list` and `tools/call` requests work independently. An unsupported metadata version returns `-32022` with requested and supported versions.
- [MCP 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) uses one legacy handshake per process. Send `initialize` with protocol version, client information and capabilities. The server offers 2025-11-25 for this flow. If compatible, send `notifications/initialized` before using tools. Legacy `ping` is available throughout. Modern requests cannot advance the legacy handshake.
- Each [stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) frame is one UTF-8 JSON-RPC object terminated by LF. IDs are strings or integers representable as signed or unsigned 64-bit values. Notifications receive no reply. There are no batches, cursors, subscriptions, tasks or server-initiated requests. Responses are flushed individually. EOF ends the process.

## Limits and verification

Input is capped at 65,536 bytes before LF, counting any CR. A larger frame is drained through LF without accumulating the remainder. Invalid JSON, invalid UTF-8 and missing final LF produce parse errors. The JSON decoder retains its default nesting limit. The process handles one message at a time, with no worker pool or pending work. It accepts 60 `tools/call` attempts per one-second window across both revisions. Excess calls return application error 1001. Output is bounded by the embedded data and input size. No request bodies are logged.

All three operations are finite in-memory lookups. Cancellation notifications are consumed after any preceding reply. There is no preemption or wall-clock deadline on blocked pipes. Clients should enforce timeouts and close or terminate their subprocess if unresponsive. Long-running tools would require active cancellation, deadlines, resource isolation and audit records.

The CI [protocol test](../../tests/mcp.py) runs the executable in an empty directory, exercises both revisions, checks [tool errors](https://modelcontextprotocol.io/specification/2026-07-28/server/tools), verifies framing and recovery, and emits three descriptors for schema validation. A Rust unit test checks the call window with explicit timestamps.
