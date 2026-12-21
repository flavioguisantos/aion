# ADR-0040 — Artifact references for workflow deliverables

Status — Accepted for experimental manual tracking (E29)

## Decision

When marking a role `passed`, an operator can record which artifact corresponds to each planned deliverable. Reviewers can then find the work product and the evidence used to assess it in the same history event.

Use the [workflow report](0041-workflow-report.md) to see each reference next to the corresponding gate or deliverable.

```sh
aion workflow transition DIR analyst passed --revision 1 --artifact 3=questions --evidence 2=decisions --artifact 1=cases --evidence 1=review
```

Here the analyst links “Open questions” and “Use cases” and leaves “Acceptance criteria” without an artifact ID. Both [review gates](0036-workflow-evidence.md) still require evidence.

Use `--artifact N=REF` at most once per deliverable. Count from 1 in the role's `deliverables` array. Use decimal digits without signs or leading zeros. The operator may interleave artifact and evidence flags in any order after the revision. The two sets of positions are independent.

Each ID follows the evidence syntax, `[A-Za-z0-9][A-Za-z0-9._-]{0,63}`. IDs are case sensitive. The same ID may cover multiple deliverables. The operator keeps the underlying artifacts and checks their contents. AION stores only the IDs. It never resolves, fetches, hashes or executes the referenced artifacts. Recording them grants no permissions or approvals.

## State version 1.5

New workflows, successful writes and state diagnostics use version `1.5`. The [plan](0034-workflow-plan.md) stays at `1.0`. The example above records this event at revision 2.

```json
{
  "artifacts": [
    {"deliverable": 1, "reference": "cases"},
    {"deliverable": 3, "reference": "questions"}
  ],
  "evidence": [
    {"gate": 1, "reference": "review"},
    {"gate": 2, "reference": "decisions"}
  ],
  "from": "running",
  "revision": 2,
  "role": "analyst",
  "to": "passed"
}
```

The CLI omits `artifacts` when no IDs are supplied. Otherwise the array must contain one or more entries in strictly increasing deliverable order. Only a `passed` event at or after `evidence_required_from_revision` can contain this field. Replay validates each position against the role's planned deliverables and checks the exact shape and order through the [canonical snapshot comparison](0035-workflow-state.md#storage-and-recovery).

Invalid arguments produce exit 2 and `E-USAGE-001` before storage access. Invalid histories produce exit 1 and `E-WORKFLOW-STATE`. The existing revision, locking, storage, [retry](0037-workflow-retry.md), [pause](0038-workflow-pause.md) and [cancellation](0039-workflow-cancel.md) rules still apply.

## Compatibility

`status` returns the exact bytes of valid snapshots from versions 1.0 through 1.4. These versions reject the `artifacts` field. The first successful write upgrades the snapshot to 1.5 while preserving all earlier events. A version 1.0 workflow starts requiring evidence at the revision being committed. Versions 1.1 through 1.4 retain their existing cutoff. A canceled 1.4 workflow stays read-only at version 1.4.
