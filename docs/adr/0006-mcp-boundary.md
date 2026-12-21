# ADR-0006 — MCP boundary

Status — Accepted for the experimental read-only adapter (E21–E22, E31–E32)

## Decision

Launch `aion mcp serve --transport stdio` as a local subprocess. The only advertised capability is tools. By default the adapter uses data bundled in the executable. At launch the operator can authorize one project, one workflow or both. Each flag may appear once after `stdio`, in either order. The server exposes no general file access, environment credentials, subprocesses, network, shell, compiler execution, package resolution or agents.

| Tool | Arguments | Result |
| --- | --- | --- |
| `language.spec` | Empty | Bundled [specification](../language/spec.md) as Markdown with LF line endings |
| `target.list` | Empty | Object with a `targets` array of experimental build IDs |
| `target.inspect` | `target` from that list | [Target descriptor](../../schemas/target.schema.json) with host constraints, SDK requirements and supported capabilities |
| `project.inspect` | Empty | Validated manifest summary for the startup workspace, available only with `--workspace` |
| `workflow.report` | Empty | [Workflow report](0041-workflow-report.md) for the committed startup revision, available only with `--workflow` |

The target catalog describes experimental builds independently of installed tools. Linux descriptors cover native GNU servers. The WASI descriptor covers the scalar CLI release gate on Linux x86_64. A listed capability grants no permissions. Target, project and workflow results carry both `structuredContent` and its JSON text. Tools advertise closed JSON Schema 2020-12 input objects and read-only, closed-world hints. The implementation independently validates arguments. Unknown tools and malformed calls return `-32602`. Invalid inputs to a known tool return a text result with `isError: true`, without reflecting arguments.

## Workspace snapshot

The local launcher authorizes exactly one project with `aion mcp serve --transport stdio --workspace ABSOLUTE_DIRECTORY`. The directory must directly contain `aion.toml`. Without that flag the server neither advertises nor accepts `project.inspect`. Requests cannot grant access, change the root or choose a path. Both protocol revisions share the snapshot.

The process normalizes CRLF to LF for the manifest and applies the [CLI manifest validator](../../crates/aion-cli/src/project.rs).

The process keeps only `schema_version`, `name`, `version`, `edition`, `kind`, `profile` (default `std`), the declared relative `entry`, sorted `targets` and sorted direct dependency names in `dependencies` (up to 63). Review these values before authorizing a client. Treat them as untrusted data. Comments, raw contents, server configuration, dependency paths and absolute paths are excluded. There is no tree walk, entry check, lockfile access, dependency resolution or code execution. Restart the server to refresh the snapshot.

## Workflow snapshot

The launcher authorizes exactly one workflow with `aion mcp serve --transport stdio --workflow ABSOLUTE_DIRECTORY`. The directory must directly contain `workflow.json`. Without this flag the server neither advertises nor accepts `workflow.report`, even when a workspace contains a workflow. Both protocol revisions accept omitted arguments or `{}`. The client cannot select a path, revision or role.

The adapter passes the original bytes to the [CLI replay and report code](../../crates/aion-cli/src/workflow/state.rs). Replay requires the canonical snapshot including its final LF. The adapter retains only the [report](../../schemas/workflow-report.schema.json), excluding the history and storage paths. It never opens the lock, staging file or referenced material. Review evidence and artifact IDs before sharing them. Treat all IDs as unverified data.

## Startup file access

Before reading stdin, the process reads at most 65,536 bytes of UTF-8 plus one overflow byte per authorized file. If any requested directory or file is invalid or unreadable, or the platform lacks support, startup fails with exit 3 and a generic stderr message. No path, parse diagnostics or partial session are returned. An invalid command shape exits with 2.

The [shared reader](../../crates/aion-cli/src/mcp/snapshot.rs) accepts an absolute path with 1–64 ordinary components, up to 4,096 UTF-8 bytes. It rejects control characters, dot components and links. Each input must be a regular file with exactly one hard link. File size and modification time are checked across the bounded read.

- On Linux, a trusted procfs at `/proc` is required. The reader pins each component with [O_PATH and O_NOFOLLOW](https://man7.org/linux/man-pages/man2/open.2.html), using `/proc/self/fd` to refer to the open parent. It checks the file's type, device and link count before reopening the pinned object for reading. It checks link count and change time again after the read.
- On Windows, use an absolute drive-letter path. UNC, device prefixes and stream syntax are rejected. The reader holds directory handles without write or delete sharing and uses [FILE_FLAG_OPEN_REPARSE_POINT](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) for each component. It rejects reparse points and offline or recall attributes. The pinned [winapi-util](https://docs.rs/winapi-util/0.1.11/winapi_util/file/fn.information.html) wrapper checks the open file's link count because [Rust's Windows link count API](https://doc.rust-lang.org/std/os/windows/fs/trait.MetadataExt.html#tymethod.number_of_links) is unstable on the project's toolchain.

Use a trusted local filesystem and stable directories during startup. The checks assume operator control of mounts, drive mappings and filesystem providers. They cannot reliably identify network-backed volumes or same-device bind mounts. They do not provide transactional isolation against concurrent writers. After startup, edits, removal and renaming have no effect on tool calls. Restart to refresh the snapshots.

## Protocol

- [MCP 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) uses per-request `params._meta`. Supply `io.modelcontextprotocol/protocolVersion` and an object for `io.modelcontextprotocol/clientCapabilities`. Client identity is optional. [Discovery](https://modelcontextprotocol.io/specification/2026-07-28/server/discover) via `server/discover` is optional for clients. Direct `tools/list` and `tools/call` requests work independently. An unsupported metadata version returns `-32022` with requested and supported versions. Discovery and tool listing declare `ttlMs: 0` and `cacheScope: "private"` so clients treat results as immediately stale and keep them out of shared caches. [Cache semantics](https://py.sdk.modelcontextprotocol.io/client/caching/)
- [MCP 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) uses one legacy handshake per process. Send `initialize` with protocol version, client information and capabilities. The server offers 2025-11-25 for this flow. If compatible, send `notifications/initialized` before using tools. Legacy `ping` is available throughout. Modern requests cannot advance the legacy handshake.
- Each [stdio](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/stdio) frame is one UTF-8 JSON-RPC object terminated by LF. IDs are strings or integers representable as signed or unsigned 64-bit values. Notifications receive no reply. There are no batches, cursors, subscriptions, tasks or server-initiated requests. Responses are flushed individually. EOF ends the process.

## Limits and verification

Input is capped at 65,536 bytes before LF, counting any CR. A larger frame is drained through LF without accumulating the remainder. Invalid JSON, invalid UTF-8 and missing final LF produce parse errors. The JSON decoder retains its default nesting limit. The process handles one message at a time, with no worker pool or pending work. It accepts 60 `tools/call` attempts per one-second window across both revisions. Excess calls return application error 1001. Output is bounded by the embedded data, snapshot and input size. No request bodies are logged.

All tool calls are finite in-memory lookups. Cancellation notifications are consumed after any preceding reply. There is no preemption or wall-clock deadline on startup filesystem access or blocked pipes. Clients should enforce timeouts and close or terminate their subprocess if unresponsive. Long-running tools would require active cancellation, deadlines, resource isolation and audit records.

The CI [protocol test](../../tests/mcp.py) runs the executable in an empty directory, exercises both revisions, checks [tool errors](https://modelcontextprotocol.io/specification/2026-07-28/server/tools), verifies framing and recovery, and emits three target descriptors for schema validation. On Windows and Linux it also emits a canceled workflow report and checks independent and combined scopes, invalid arguments, invalid snapshots, links, size limits and removal after startup. [CLI integration tests](../../crates/aion-cli/tests/cli.rs) compare the MCP report with the CLI across state versions 1.0 through 1.5. A Rust unit test checks the call window with explicit timestamps.

The opt-in [SDK test](../../tests/mcp_sdk.py) uses the official Python SDK 2.4.0 `Client` with `StdioServerParameters`. It checks 2026-07-28 discovery in `auto` mode, the 2025-11-25 handshake in `legacy` mode, server identity, both tool catalogs, and calls with and without the startup flags. It verifies text and structured results for `target.list`, `project.inspect`, and `workflow.report`, including full CLI report parity for a temporary canceled workflow. It also verifies the JSON-RPC error for a tool lacking startup authorization and the tool error for an invalid argument. The SDK's result validation stays enabled. [SDK distribution](https://pypi.org/project/mcp/2.4.0/) · [stdio client documentation](https://py.sdk.modelcontextprotocol.io/client/transports/#stdio) · [Reproduction](../../README.md#verify-with-the-official-mcp-python-sdk)
