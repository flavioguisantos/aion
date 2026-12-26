# AION

Experimental static checker and CLI project generator. AION checks local packages, names, function calls, i32 and bool types, mutable variables and terminal branches without an AI service. A separate [portability experiment](examples/shared-cart/README.md) compiles a small pure subset via Rust for Linux and WASI. General-purpose build, run, registry access and target certification are pending.

The experimental [M3 checker](docs/language/spec.md) tracks resource moves, call-scoped borrows and declared effects. Compare [a valid transfer](tests/compile-pass/transfer.aion) with [use after move](tests/compile-fail/moved.aion). The separate [resource probe](docs/adr/0003-memory.md) emits a Rust module with deterministic cleanup for host-supplied values. To inspect it, run `aion probe tests/resources/cleanup.aion emit-resource`.

## Try it

Use Rust 1.90.0 with Cargo, rustfmt, Clippy and a native linker in an authorized isolated workspace. From the repository root choose an unused project name.

```sh
cargo build --workspace --locked
cargo run --locked -p aion-cli -- new my-app --template cli
cargo run --locked -p aion-cli -- check my-app/src/main.aion --json
cargo run --locked -p aion-cli -- check tests/compile-pass/cart.aion --json
cargo run --locked -p aion-cli -- check tests/projects/cart --locked --json
cargo run --locked -p aion-cli -- test examples/shared-cart --target linux-x86_64 --json
cargo run --locked -p aion-cli -- probe examples/shared-cart --target wasm32-wasip1 eval 3 125
```

The final command evaluates the [linked cart](examples/shared-cart/README.md) with the reference interpreter and prints `375`. The isolated Linux test suite separately compiles and runs both target adapters.

### Plan and track an agent workflow

```sh
aion workflow plan
aion workflow plan --ui --database --infrastructure --public-docs
```

Declare the parts of the project affected by the change. The first example plans an internal change with five roles. The second selects all nine. The command prints a JSON plan with the reason for each decision and the selected roles' dependencies, deliverables and review gates. It grants no permissions. Run it again with updated flags when the scope changes. [Planner contract](docs/adr/0034-workflow-plan.md)

Record progress in a new directory under a trusted local parent. Use the current revision from the last successful command or from `status`.

```sh
aion workflow init my-workflow --public-docs
aion workflow transition my-workflow analyst running --revision 0
aion workflow transition my-workflow analyst passed --revision 1 --evidence 1=acceptance-review --evidence 2=decisions-log --artifact 2=criteria-v1
aion workflow status my-workflow
```

Mark a role `passed` after reviewing its gates. Supply one evidence ID for each item in the role's `gates` array, numbered from 1. In the example, the analyst records references for reviewing the acceptance criteria and resolving critical questions. The CLI stores the IDs and checks their coverage. The operator reviews the underlying evidence. [Gate evidence contract](docs/adr/0036-workflow-evidence.md)

You can also link an artifact to any planned deliverable when marking a role `passed`. In this example, `--artifact 2=criteria-v1` links `criteria-v1` to the analyst's second deliverable, “Acceptance criteria”. Count from 1 in the role's `deliverables` array. Each deliverable accepts one optional ID. The CLI records these IDs in the history without opening files or contacting external services. [Artifact references and older workflows](docs/adr/0040-workflow-artifacts.md)

If a role fails, review the failure and use `retry` to record another attempt. Continuing the example above, the architect fails the first review and passes the second.

```sh
aion workflow transition my-workflow architect running --revision 2
aion workflow transition my-workflow architect failed --revision 3
aion workflow retry my-workflow architect --revision 4
aion workflow transition my-workflow architect passed --revision 5 --evidence 1=design-review
```

Each role gets three attempts including its first start. Check `roles[].attempts` in `status` for the count. Resume a `blocked` role with `transition` to `running` on the same attempt. [Retry contract](docs/adr/0037-workflow-retry.md)

To pause the entire workflow, use the current revision from `status`. In this example the revision is 6 after the architect passes. While `workflow_state` is `paused`, you can read `status` and `report` but the CLI rejects `transition` and `retry`.

```sh
aion workflow pause my-workflow --revision 6
aion workflow status my-workflow
aion workflow resume my-workflow --revision 7
```

The workflow is now `active` at revision 8. Pausing and resuming preserve all role states, attempts, evidence and artifact references. [Pause and resume contract](docs/adr/0038-workflow-pause.md)

To end tracking permanently, cancel the workflow at its current revision. You can also cancel directly while paused.

```sh
aion workflow cancel my-workflow --revision 8
aion workflow status my-workflow
aion workflow report my-workflow
```

The example ends at revision 9 with `workflow_state` set to `canceled`. You can still read the complete history with `status` and review results by role with `report`. These controls leave processes and agents untouched. Start new work in a new directory. [Cancellation contract](docs/adr/0039-workflow-cancel.md)

Run `aion workflow report DIR` at any revision to see the nine roles, their states and attempts, and each planned gate or deliverable alongside its recorded ID. In this example, the analyst's second deliverable shows `criteria-v1` and the architect has two attempts with `passed_revision` 6. A `null` reference means no ID was recorded. The report reads the committed snapshot without changing it or opening any referenced material. [Report fields and legacy workflows](docs/adr/0041-workflow-report.md)

#### Run the manual workflow with hello-api

Use an isolated, unprivileged native Linux GNU x86_64 or ARM64 host with Python 3.10+, the pinned Rust toolchain, GNU timeout and the [offline server dependency cache](#local-http-server). From the repository root, choose a new evidence directory.

```sh
cargo build --locked --offline -p aion-cli
python3 -B tests/workflow_service.py target/debug/aion --evidence-dir workflow-service-evidence
target/debug/aion workflow report workflow-service-evidence
```

The script creates the reviewed `hello-api` template in a private temporary directory and uses an ephemeral loopback port. It checks a five-role plan for an internal health-handler change and a separate nine-role plan for UI, database, infrastructure and public docs. It records a real failed HTTP health probe as a developer failure and verifies that QA cannot start. The script restores the handler, refreshes the lock and retries the developer role. The locked check, five server checks and offline capability and dependency audit supply evidence for the manual workflow. The CLI report and both authorized read-only MCP tools are checked in the same run.

Compare `test-failure.json`, `qa-blocked.json` and `check-and-test.json` for recovery, and `workflow.json`, `workflow-report.json` and `mcp-report.json` for the final audit trail. Evidence and artifact IDs name files in the bundle. The temporary binary hash in the test report can vary by run and architecture. Omit `--evidence-dir` to discard the bundle after verification.

The script records operator fixture attestations for the manual reviews and reuses the successful test output for QA. The nine-role scenario ends at planning. The run grants no permissions and uses no model calls, external actions or release certification. [M4 server and packaging verification](AION/plano/29_ROADMAP.md#aceite-experimental-de-m4-em-2026-12-20)

### Read-only MCP server

Configure a local MCP client to launch the built `aion` executable with arguments `["mcp", "serve", "--transport", "stdio"]`. It answers from the binary without opening a project. Use `language.spec` or `target.list` with empty arguments, then call `target.inspect` with an ID from the list, for example `{"target":"linux-arm64"}`.

For a one-request check, run `aion mcp serve --transport stdio` and send this line on stdin. Close stdin to exit.

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"target.list","arguments":{}}}
```

The response includes `linux-x86_64`, `linux-arm64` and `wasm32-wasip1` in `result.structuredContent.targets`. [ADR-0006](docs/adr/0006-mcp-boundary.md) covers the 2025-11-25 handshake, limits and unsupported operations.

To share one reviewed project's manifest summary on Windows or Linux, append `--workspace` and the absolute path to its local directory at startup. From the repository root, run `aion mcp serve --transport stdio --workspace "$PWD/tests/projects/cart"` and send this line.

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"project.inspect","arguments":{}}}
```

The result includes `name: "cart"`, `entry: "src/main.aion"` and `dependencies: ["pricing"]`. These are declarations in `aion.toml`. The server reads only the manifest at startup, skips sources and dependency resolution, and rejects path arguments. Restart to refresh it. Use a stable local directory without links or mapped drives. [Workspace requirements](docs/adr/0006-mcp-boundary.md#workspace-snapshot) apply.

To share the [workflow report](docs/adr/0041-workflow-report.md), review `aion workflow report my-workflow` first. The client will see the recorded evidence and artifact IDs. On Windows or Linux, launch `aion mcp serve --transport stdio --workflow "$PWD/my-workflow"` from the directory containing the example workflow and send this line.

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"workflow.report","arguments":{}}}
```

The server reads `workflow.json` once at startup. The completed example returns revision 9 and `workflow_state: "canceled"` in `result.structuredContent`. Restart to see later changes. You can supply `--workspace` and `--workflow` once each in either order. Each flag requires an absolute directory and enables only its own tool. If either [snapshot](docs/adr/0006-mcp-boundary.md#workflow-snapshot) fails validation, the server exits before accepting requests.

#### Verify with the official MCP Python SDK

From the repository root on an isolated Ubuntu 24.04 x86_64 runner with Rust and Python 3.12 with `venv` and `pip`, run this opt-in test. The SDK is installed in a temporary virtual environment. Once the prerequisites and dependencies are available, the test uses only the local executable and temporary fixtures.

```sh
cargo build --locked -p aion-cli
mcp_env=$(mktemp -d)
python3 -m venv "$mcp_env/venv"
"$mcp_env/venv/bin/python" -I -m pip --isolated --disable-pip-version-check install \
  --index-url https://pypi.org/simple --only-binary=:all: --require-hashes -r tests/mcp-sdk-requirements.txt
env -i PATH=/usr/bin:/bin "$mcp_env/venv/bin/python" -I -B tests/mcp_sdk.py target/debug/aion
```

The check uses the SDK's `auto` discovery and `legacy` handshake over stdio and requires both negotiated revisions to pass. It verifies the default and authorized catalogs and compares the workflow tool output with `aion workflow report`. [SDK protocol modes](https://py.sdk.modelcontextprotocol.io/protocol-versions/) · [Verification scope](docs/adr/0006-mcp-boundary.md#limits-and-verification)

### Local HTTP server

The example uses x86_64. On [Linux ARM64](docs/adr/0027-linux-server-targets.md), add `--target linux-arm64` to the server creation command, use `linux-arm64` for tests, builds and output paths, and package with `--arch arm64`.

On an isolated native Linux GNU host, use an unprivileged account with Rust 1.90.0, Cargo, GNU timeout and a native linker. From the repository root, prepare the pinned adapter cache once with `cargo fetch --locked --manifest-path crates/aion-server/Cargo.toml`. Then, with the built AION CLI on PATH, run:

```sh
aion new hello-api --template server
aion check hello-api
aion lock hello-api
aion audit hello-api --dependencies --capabilities --json
aion sbom hello-api --json > hello-api.cdx.json
aion sbom hello-api --check hello-api.cdx.json --json
aion test hello-api --target linux-x86_64 --json
aion build hello-api --profile dev --target linux-x86_64 --json
```

For an [unsigned local OCI archive](docs/adr/0016-server-sbom.md#e16-local-image), use the same isolated Linux host with static glibc development files, GNU readelf and GNU tar. Stop any process using the configured port first. Packaging starts the test server and checks its shutdown.

```sh
aion package oci hello-api --product server --arch amd64 --json
```

Find `image.tar`, `report.json` and `sbom.cdx.json` under `hello-api/out/server/linux-x86_64/oci/<run>/`. The archive contains just the static server in its filesystem. No registry or Docker daemon is needed for packaging.

Combine the `image.tar` files from the two native builds into a new [local OCI image layout](docs/adr/0027-linux-server-targets.md#e18-local-multi-platform-index).

```sh
aion package oci-index --amd64 amd64/image.tar --arm64 arm64/image.tar --output hello-api-oci --json
```

The resulting `index.json` lists Linux amd64 and arm64. Both manifests and their blobs are available under `blobs/sha256/`. Assembly runs offline on Windows or Linux and reads the existing archives without rebuilding them.

### Local Kubernetes bundle

Add `pod_ipv4 = true` under `[capabilities.server]` in `hello-api/aion.toml`. Keep the default fixed port 8080 available during packaging, or declare another port from 1024 to 65535.

```sh
aion lock hello-api
aion package kubernetes hello-api --product server --arch amd64 --json
```

The [bundle report](docs/adr/0017-local-kubernetes.md) locates the image and manifest. Load `image.tar` with `kind load image-archive` into a disposable cluster, then apply `kubernetes.json` using that cluster's explicit kubeconfig and a dedicated namespace. The generated Deployment starts three replicas behind an internal Service with startup, readiness and liveness probes. The CLI's default server invocation still listens on loopback. CI retains the admitted cluster test results and lifecycle logs.

Set `metrics_listen = "127.0.0.1:9100"` under `[capabilities.server]` and regenerate the lock before building or packaging to enable `GET /metrics`. The [Prometheus endpoint](docs/adr/0017-local-kubernetes.md#application-metrics) reports HTTP response counts by status class and active application connections. Scrape it over loopback from the server's network namespace. The kind proof retains before-and-after samples for all three replicas.

### Server checks

The [CycloneDX SBOM](docs/adr/0016-server-sbom.md) covers the locked AION and Cargo dependencies. Each server build writes `sbom.cdx.json` next to the executable and records its SHA-256 in `report.json`.

The [offline audit](docs/adr/0031-server-audit.md) checks the project lock, permissions and runtime inventory. To [check for known vulnerabilities](docs/adr/0033-server-advisories.md), prepare a fresh local index with Python 3.11+ from the repository root. Use a new output path on each refresh.

```sh
curl -q -fsS --max-time 60 --max-filesize 33554432 https://storage.googleapis.com/osv-vulnerabilities/crates.io/all.zip -o target/osv.zip
python3 -I -B tools/prepare_osv.py target/osv.zip target/osv.json
aion audit hello-api --vulnerabilities target/osv.json --json
```

The [server test](docs/adr/0032-server-tests.md) compiles and runs a temporary binary on the configured loopback port. Keep the port available and ensure `/bin/kill` is present for the SIGTERM check. The test reports five checks and leaves the project output directory untouched.

Run the reported artifact relative to the project directory. The default [manifest](templates/server/aion.toml) permits only 127.0.0.1 on port 8080. Use `curl http://127.0.0.1:8080/healthz` in a second terminal. Ctrl+C or SIGTERM starts shutdown. See [the HTTP contract](docs/adr/0010-http-lifecycle.md) for limits. This development build is local and unsigned.

For [cart quotes](docs/adr/0024-cart-contract.md), stop hello-api and repeat the steps above using `aion new shop --template cart-server` and the directory `shop`. With the new artifact running, the following request returns `{"total_cents":375}`. A conflicting total returns HTTP 409.

```sh
curl --json '{"items":[{"product_id":1,"quantity":3}]}' http://127.0.0.1:8080/cart/quote
```

### Local cart worker

In a trusted private directory on Linux, set `BINARY` to the absolute path of the cart-server artifact above. Run as its non-root operator.

```sh
mkdir -m 700 receipts
for attempt in 1 2; do
  printf '%s' '{"items":[{"product_id":1,"quantity":3}]}' | "$BINARY" --worker job-1
done
```

Expect one `committed` and one `replayed` result at 375 cents. Keep the same directory for retries. [Worker contract and recovery](docs/adr/0030-local-worker.md).

The experimental [release gate](docs/adr/0021-release-gate.md) runs generated programs. Use it only with reviewed projects in an isolated Linux x86_64 environment. It creates unsigned local candidates for Linux and WASI. Distribution remains disabled.

The [cart project](tests/projects/cart/aion.toml) imports a public function from [pricing](tests/projects/cart/packages/pricing/src/lib.aion). After reviewing intentional changes, run `aion lock tests/projects/cart` to refresh the [local lockfile](docs/adr/0007-package-integrity.md). Commit it alongside the manifests and sources.

A successful check returns an empty `diagnostics` list with `schema_version` 1.1 and `scope` set to `semantic`. Check `tests/compile-fail/duplicate.aion` to see a duplicate at line 4 and its first declaration at line 3. Clients using the original grammar and JSON 1.0 should add `--syntax-only`. The checker never runs AION code.

The locally built Windows executable can also be invoked with `.\target\debug\aion.exe --help`. Build artifacts and local tools are ignored by Git.

[Grammar and CLI](docs/language/spec.md) · [Architecture](docs/architecture/README.md) · [Verification](CONTRIBUTING.md) · [Compatibility](docs/targets/compatibility.md) · [Project plan](AION/README.md)

License selection is pending maintainer approval.
