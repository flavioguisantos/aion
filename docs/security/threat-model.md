# Initial threat model

| Boundary | Failure | Control and remaining exposure |
|---|---|---|
| Source bytes | Invalid UTF-8, oversized input, deep nesting | CLI reads at most 1 MiB plus one byte. Baseline recovery is bounded. Grammar 0.2 limits expression depth and diagnostic count. Library callers supply their own byte budget. |
| Local paths | Overwrite or traversal | Creation accepts a single project name. Directory and files use exclusive creation. A partial project can remain on I/O failure. Reads follow filesystem links. Avoid untrusted concurrent writers and special devices. |
| Output | Injection or disclosure | JSON serialization escapes control characters. Reports can contain paths and identifiers. Treat diagnostics as untrusted data. |
| Dependencies and CI | Compromised build script or runner | Locked versions, pinned checkout, read-only repository access, isolated builds. Independent license and vulnerability reviews remain pending. |
| Future packages and agents | Privilege escalation or data leakage | No execution service is exposed. Require explicit permissions, isolation, quotas, review and approval before introducing one. |

Review these boundaries whenever a capability, dependency or input format changes.
