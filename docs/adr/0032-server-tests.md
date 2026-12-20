# ADR-0032 — Local server tests through the CLI

Status — E13 experimental, Linux x86_64 GNU

## Command

Run `aion test DIR --target linux-x86_64 --json` on a reviewed server project in an isolated environment as a non-root user. The command executes code and opens a loopback socket. Use the same trusted Cargo cache and toolchain as the [development build](0010-http-lifecycle.md), plus /bin/kill. The default directory is the current directory. CLI products retain their [reference suite](0021-release-gate.md).

Server tests require the project lock, semantic checks and the reviewed runtime inventory. Compile offline in a private temporary directory, using the same inputs as the development build. Start only the newly compiled executable with an empty environment and closed stdin. No previously published artifact is used. The CLI observes the listening event and checks that the reported address matches the manifest. Port zero permits an ephemeral loopback port. A fixed port must be available.

## Five checks

| Name | Expected result |
|---|---|
| health | GET at the configured health path returns 200 and JSON status ok |
| readiness | Same response on the readiness path |
| startup | Same response on the startup path |
| cart_route | POST /cart/quote with empty JSON input returns 400 invalid_cart for cart-server or 404 not_found for the probe-only server |
| sigterm | The child reports draining and stopped in sequence and exits successfully after SIGTERM |

Allow five seconds for startup, three seconds per socket operation and the project's grace period plus two seconds for shutdown. Limit captured events to 4 KiB and each HTTP response to 16 KiB. On a failed check, stop and reap the child. Temporary build files are removed on normal return and handled failures.

## Reporting and limits

Exit zero returns the [test report](../../schemas/server-test.schema.json) on stdout with --json. The report lists the five passed checks and SHA-256 hashes of the normalized project lock and temporary executable. Redirect stdout to retain the report. The command writes no project artifact. A later build can have a different binary hash. The report always sets verified to false.

Preflight and compilation failures retain their diagnostic codes. A failed runtime check returns exit one with E-SERVER-004 and the failing stage in the semantic diagnostic envelope. No partial success report is issued.

The [integration suite](../../tests/server_http.py) checks both templates and an unhealthy AION handler. Pricing vectors, worker redelivery, occupied ports and in-flight shutdown remain separate integration tests. Host isolation, release certification and recovery after forcibly terminating the CLI are outside this command.
