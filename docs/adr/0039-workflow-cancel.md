# ADR-0039 — Canceling a local workflow

Status — Accepted for experimental manual tracking (E28)

[ADR-0040](0040-workflow-artifacts.md) describes artifact references, the current state format and the upgrade path.

## Decision

`aion workflow cancel DIR --revision N` ends manual tracking for an `active` or `paused` workflow. Use the current revision from `aion workflow status DIR`. A paused workflow can be canceled directly. Use [pause](0038-workflow-pause.md) if you expect to resume later.

Cancellation is terminal. The CLI keeps the workflow directory and its history available through `status`. Start new work with `init` in a new directory. The command grants no permissions and has no effect on processes or agents.

## State version 1.4

New workflows, successful writes and state diagnostics use schema version `1.4`. The plan stays at `1.0`. Cancellation sets `workflow_state` to `canceled` and advances the revision once. For example, canceling at revision 8 appends one event.

```json
{"control":"cancel","revision":9}
```

The separate control event preserves each role's last state, dependencies, attempts and gate evidence. A role recorded as `running` stays that way in the final snapshot. Replay applies the same rules as live writes and checks the canonical bytes. It rejects any event after cancellation, including another cancellation. It also rejects extra event fields and any mismatch between the history and the final state.

The [storage and recovery rules](0035-workflow-state.md#storage-and-recovery) apply, including the writer lock, revision check, atomic replacement and limits of 256 events and 65,536 bytes. A pause still requires two free events. At revision 255 either an active or a paused workflow can spend the last event on cancellation. An active workflow with a full history has no room to cancel.

## Compatibility

`status` preserves the exact bytes and schema version of valid 1.0 through 1.3 snapshots. Versions 1.0 through 1.2 start active and reject all control events. Version 1.3 supports only pause and resume. The first successful write upgrades directly to 1.4 and preserves all earlier events, including [retries](0037-workflow-retry.md) from version 1.2 onward.

Versions 1.1 through 1.3 keep their [evidence cutoff](0036-workflow-evidence.md). For version 1.0 the cutoff is the revision of the first successful write, including a cancellation. Earlier passes retain their original form. Replay rejects controls and retries before the cutoff.

## Refusals

| Exit | Diagnostic | Reason |
| --- | --- | --- |
| 2 | `E-USAGE-001` | Invalid arguments, including a role or evidence on cancellation |
| 1 | `E-WORKFLOW-BUSY` | Another writer holds the lock |
| 1 | `E-WORKFLOW-STATE` | Invalid snapshot or history |
| 1 | `E-WORKFLOW-REVISION` | Stale revision, even after cancellation |
| 1 | `E-WORKFLOW-CANCELED` | Transition, retry, pause, resume or cancel at the current revision of a canceled workflow, even with a full history |
| 1 | `E-WORKFLOW-LIMIT` | Insufficient space to record the cancellation |

These refusals preserve the committed and staged files. The other [workflow diagnostics](0035-workflow-state.md#json-contract) still apply.
