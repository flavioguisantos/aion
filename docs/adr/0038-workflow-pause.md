# ADR-0038 — Pausing and resuming a local workflow

Status — Accepted for experimental manual tracking (E27)

[ADR-0039](0039-workflow-cancel.md) adds cancellation from either active or paused workflows. [ADR-0040](0040-workflow-artifacts.md) describes artifact references, the current state format and the upgrade path.

## Decision

A manual workflow starts `active`. The operator can pause all role changes with one command. This preserves the difference between a role already waiting on a blocker and one that was running when the operator paused the workflow.

| Command | Required workflow state | Result |
| --- | --- | --- |
| `aion workflow pause DIR --revision N` | `active` | `paused` |
| `aion workflow resume DIR --revision N` | `paused` | `active` |

Use the current revision from `aion workflow status DIR`. In E27, `status` remains available while paused and `resume` is the only allowed change. Both controls preserve every role's state, dependencies, attempt count and gate evidence. A blocked role remains blocked after the workflow resumes. A failed role still requires an explicit [retry](0037-workflow-retry.md).

The commands affect only the local record. They grant no permissions, start or suspend no processes and make no agent calls. Cancellation is outside E27.

## State version 1.3

New workflows, successful writes and state diagnostics use schema version `1.3`. The plan remains at `1.0`. The snapshot adds `workflow_state` with value `active` or `paused`. Each control appends one event to the same history as role changes and advances the revision once. For example, a pause at revision 6 followed by a resume produces these two entries.

```json
[
  {"control":"pause","revision":7},
  {"control":"resume","revision":8}
]
```

Control events contain exactly `control` and `revision`. Role events keep their existing format. Replay starts active, applies the same rules as live writes and compares the entire reconstructed snapshot with the committed bytes. It rejects mixed event shapes, controls out of order, role changes during a pause and inconsistent final states. This record has no independent tamper protection.

The [storage and recovery rules](0035-workflow-state.md#storage-and-recovery) apply to all writers. Controls share the lock, revision check, atomic replacement and limits of 256 events and 65,536 bytes. A pause requires two available events so there is always room to resume. At revision 255, a paused workflow can resume and an active workflow can still record one role change.

## Compatibility

`status` preserves the exact bytes and version of valid 1.0, 1.1 and 1.2 snapshots. These formats start active and reject all control events. The first successful write upgrades directly to 1.3 and preserves the existing history. A refused request leaves the old format intact.

Versions 1.1 and 1.2 keep their [evidence cutoff](0036-workflow-evidence.md). For version 1.0 the cutoff is the revision that commits the upgrade, even when that event is a pause. Earlier passes retain their original form. Controls and retries before the cutoff fail replay. Existing role starts and version 1.2 retries still count toward the three-attempt limit.

## Refusals

| Exit | Diagnostic | Reason |
| --- | --- | --- |
| 2 | `E-USAGE-001` | Invalid arguments, including a role or evidence on a control |
| 1 | `E-WORKFLOW-REVISION` | Stale revision |
| 1 | `E-WORKFLOW-PAUSED` | A transition or retry while paused |
| 1 | `E-WORKFLOW-CONTROL` | Pause while paused or resume while active |
| 1 | `E-WORKFLOW-LIMIT` | Insufficient space for the requested change and any required resume |
| 1 | `E-WORKFLOW-STATE` | Invalid snapshot or history |

These refusals preserve the committed and staged files. The other [workflow diagnostics](0035-workflow-state.md#json-contract) still apply.
