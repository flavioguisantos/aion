# Initial threat model

| Boundary | Failure | Control and remaining exposure |
|---|---|---|
| Source bytes | Invalid UTF-8, oversized input, deep nesting | CLI reads at most 1 MiB plus one byte. Baseline recovery is bounded. Grammar 0.2 limits expression depth and diagnostic count. Library callers supply their own byte budget. |
| Local paths | Overwrite or traversal | Creation accepts a single project name. Directory and files use exclusive creation. A partial project can remain on I/O failure. Reads follow filesystem links. Avoid untrusted concurrent writers and special devices. |
| Output | Injection or disclosure | JSON serialization escapes control characters. Reports can contain paths and identifiers. Treat diagnostics as untrusted data. |
| Dependencies and CI | Compromised build script or runner | Locked versions, pinned checkout, read-only repository access, isolated builds. Independent license and vulnerability reviews remain pending. |
| M2 and M3 portability probes | Generated code, build dependencies and runtime access | Only run reviewed fixtures inside an isolated test environment. The emitter uses numeric values, fixed operations and escaped domain labels. IR expansion is bounded. The harness invokes local compilers and programs with timeouts. WASI has no preopened folders. Neither Node WASI nor WSL by itself is a security boundary for arbitrary input. |
| Local packages | Traversal, drift or unexpected execution | Fixed paths below the selected root, no registry or scripts. Reject symlinks and Windows reparse points below that root. Check normalized inputs against the reviewed lock. Use a trusted workspace without concurrent writers. Checks do not prevent filesystem races or authenticate the lock. |
| Resource emission | Host payload misuse or unintended destructor behavior | Prefix lexer-validated ASCII names, restrict labels, reject effects, imports and recursion, and forbid unsafe Rust in the generated module. The host controls payloads and destructors. Compile and run reviewed hosts only in isolation. |
| Local release candidates | Generated code execution, forged results, output substitution | Use a dedicated isolated host with trusted tools and no secrets. Restrict the backend, run each build with timeouts, refuse redirected output directories and compare hashes. Reports do not authorize distribution. |
| Future remote packages and agents | Privilege escalation or data leakage | No execution service is exposed. Require explicit permissions, isolation, quotas, review and approval before introducing one. |
| HTTP development server | Listener exposure, slow connections and unintended build configuration | One explicit IPv4 loopback socket. Bound HTTP buffers, task count and connection duration. Reject root at runtime. Build the embedded locked Rust workspace offline with trusted host tools. Local clients can still access probes. No authentication or TLS. |

Review these boundaries whenever a capability, dependency or input format changes.
