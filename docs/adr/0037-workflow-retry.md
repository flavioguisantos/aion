# ADR-0037 — Manual retries for failed workflow roles

Status — Accepted for experimental manual tracking (E26)

[ADR-0038](0038-workflow-pause.md) adds pause and resume. [ADR-0039](0039-workflow-cancel.md) adds cancellation. [ADR-0040](0040-workflow-artifacts.md) describes artifact references, the current state format and the upgrade path.

## Decision

`aion workflow retry DIR ROLE --revision N` reopens one `failed` role as `running`. Use the current revision after reviewing the failure. A separate command keeps a request to start or resume work from silently consuming a retry. The command only records the decision. It launches no agents, grants no permissions and incurs no model costs.

Each role has **three attempts per workflow**. The initial start and up to two corrections give the operator a bounded recovery path. A third failure leaves that role `failed`. The limit is fixed so every reader can validate the history under the same rule.

| State change | Command | Effect on the role's attempt count |
| --- | --- | --- |
| `pending` → `running` | `transition` to `running` | Starts attempt 1 |
| `blocked` → `running` | `transition` to `running` | Resumes the current attempt |
| `failed` → `running` | `retry` | Starts attempt 2 or 3 |

Only a running role can move to `failed`, `blocked` or `passed`. The [gate evidence requirements](0036-workflow-evidence.md) apply to every new pass. All dependencies must have passed before a start or retry. A failed role continues to hold up dependent roles until it passes. Passed and skipped roles remain final.

## State version 1.2

New workflows, successful writes and state diagnostics use schema version `1.2`. The plan stays at `1.0`. The state adds `max_attempts_per_role` (3) and `attempts` on every role (initially 0, including skipped roles). Each retry appends one event and advances the revision once. For example, after the architect fails at revision 4, a successful retry records the following event.

```json
{"from":"failed","revision":5,"role":"architect","to":"running"}
```

Replay reconstructs the counts from the history and checks the fixed limit, dependencies, evidence and canonical snapshot. The [storage and recovery rules](0035-workflow-state.md#storage-and-recovery) still apply, including the writer lock, revision check, atomic replacement and global limits. Replay detects inconsistencies. The file has no independent protection against a complete rewrite.

## Compatibility

`status` preserves the bytes and response version of a valid 1.0 or 1.1 workflow. Neither legacy format permits a retry in its recorded history. The first successful write, including a retry, upgrades the state directly to 1.2. Existing history stays intact and previous starts count toward the limit. A previously failed role therefore resumes at attempt 2.

Version 1.1 keeps its evidence cutoff. For version 1.0, the cutoff becomes the revision of the first successful write. A retry before that cutoff would fall in the 1.0 history and fails replay.

## Refusals

| Exit | Diagnostic | Reason |
| --- | --- | --- |
| 2 | `E-USAGE-001` | Invalid retry arguments, including evidence flags |
| 1 | `E-WORKFLOW-REVISION` | Stale revision |
| 1 | `E-WORKFLOW-TRANSITION` | Retry of a role outside `failed`, or an ordinary transition out of `failed` |
| 1 | `E-WORKFLOW-ATTEMPTS` | A failed role has used all three attempts |
| 1 | `E-WORKFLOW-STATE` | An inconsistent snapshot, including an excessive retry in the history |

These refusals leave the committed state and any staging file unchanged. The other [workflow diagnostics](0035-workflow-state.md#json-contract) still apply.
