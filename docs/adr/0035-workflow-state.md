# ADR-0035 — Local workflow state

Status — Accepted for experimental manual tracking (E24)

This record describes the original version 1.0 state and transition contract. Current commands also follow [ADR-0036 for evidence](0036-workflow-evidence.md), [ADR-0037 for retries](0037-workflow-retry.md), [ADR-0038 for pausing and resuming a workflow](0038-workflow-pause.md), [ADR-0039 for cancellation](0039-workflow-cancel.md) and [ADR-0040 for artifact references](0040-workflow-artifacts.md).

## Decision

`aion workflow init DIR [--ui] [--database] [--infrastructure] [--public-docs]` creates a workflow in a new directory under an existing trusted local parent. It uses the [E23 plan](0034-workflow-plan.md). The selected roles start at `pending`. The other roles are `skipped`, and the role selection remains fixed for that workflow.

`aion workflow status DIR` reads the last committed state. `aion workflow transition DIR ROLE STATE --revision N` applies one manual transition. Use the current revision and a role ID from the plan.

| Current state | Allowed next states |
| --- | --- |
| `pending` | `running` after all direct dependencies pass |
| `running` | `blocked`, `failed`, `passed` |
| `blocked` | `running` |
| `skipped`, `failed`, `passed` | None |

`passed` records the operator's attestation that the role met its gates. The CLI verifies the order of role transitions. Gate evidence, external approvals, retries after failure, workflow-wide pause and cancellation, cost controls, model calls and agent execution are outside E24.

## JSON contract

All three commands print their result or diagnostic as JSON. Successful state responses use `schema_version: "1.0"`, `scope: "workflow.state"`, `manual_only: true` and an empty `permissions` array. They include the plan's `signals` and `roles`, with a `state` field on each role. The outcome grants no permissions.

The state starts at revision 0 with empty `history`. Every committed transition increments the revision once and appends a `{revision, role, from, to}` entry. Supply `N` as a canonical unsigned decimal integer. The version 1.0 limits are 256 transitions and 65,536 bytes of state.

| Exit | Diagnostic | Meaning |
| --- | --- | --- |
| 1 | `E-WORKFLOW-STATE` | Malformed or inconsistent committed state |
| 1 | `E-WORKFLOW-BUSY` | Another writer holds the lock |
| 1 | `E-WORKFLOW-REVISION` | The supplied revision is stale |
| 1 | `E-WORKFLOW-TRANSITION` | The requested transition is invalid or a dependency is incomplete |
| 1 | `E-WORKFLOW-LIMIT` | The transition limit was reached |
| 2 | `E-USAGE-001` | Invalid command arguments |
| 3 | `E-WORKFLOW-IO` | A directory or file operation failed, including initialization at an existing path |

## Storage and recovery

`workflow.json` holds one compact JSON object terminated by LF. The CLI replays the recorded transitions against the version 1.0 plan and compares the rebuilt canonical bytes with the file. This rejects inconsistent states, duplicate keys and changes to formatting. Keep the file in the original encoding. The history provides an operational record and has no independent tamper protection.

Writers hold a [nonblocking exclusive lock](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) on the permanent `workflow.lock` file while checking the revision and committing the update. They sync the staged `workflow.tmp` file before [renaming it](https://doc.rust-lang.org/std/fs/fn.rename.html) over the committed file in the same directory. Keep the lock file and directory in place. After an interrupted update, the next valid writer reclaims any leftover staging file under the lock. A reader reads only the committed file. A concurrent update can leave a reader with the previous revision or a transient I/O error.

If a write's outcome is unclear, use `status` to see the committed revision before retrying. If initialization is interrupted before a state is committed, initialize a new directory. The commit protocol covers cooperating processes on trusted local filesystems and gives no power-loss guarantee. Keep the workflow directory and its ancestors under operator control. Avoid network filesystems and concurrent changes by external tools.
