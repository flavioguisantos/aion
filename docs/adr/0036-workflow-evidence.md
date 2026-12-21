# ADR-0036 — Workflow gate evidence references

Status — Accepted for experimental manual tracking (E25)

[ADR-0037](0037-workflow-retry.md) adds manual retries. [ADR-0038](0038-workflow-pause.md) adds pause and resume. [ADR-0039](0039-workflow-cancel.md) adds cancellation. [ADR-0040](0040-workflow-artifacts.md) describes artifact references, the current state format and the upgrade path.

## Decision

To mark a role `passed`, the operator reviews each item in the role's `gates` array and supplies one evidence ID per item.

```sh
aion workflow transition DIR analyst passed --revision N --evidence 1=acceptance-review --evidence 2=decisions-log
```

Gate numbers are canonical decimal integers, starting at 1 and following the array order. Evidence flags can appear in any order after the revision. An ID is case sensitive, 1 to 64 ASCII characters long, starts with a letter or digit, and may then include letters, digits, periods, underscores or hyphens. One ID can support multiple gates. The operator supplies artifact or review IDs and keeps the underlying records in their own system. The CLI verifies that every gate has a reference and treats references as opaque strings. It grants no approvals or permissions.

Missing, repeated, out-of-range or malformed gate references produce exit 2 and `E-USAGE-001` before storage access. Evidence is accepted only for the `passed` transition. The [E24 rules](0035-workflow-state.md) for role dependencies, revisions, storage recovery and other transitions still apply.

## State version 1.1

The state retains the E24 fields and adds `evidence_required_from_revision`. Each `passed` event at or after that revision includes an `evidence` array sorted by gate number. For example, `{"gate":1,"reference":"acceptance-review"}` is one entry. Events before the cutoff and transitions to other states omit this field. Replay verifies the evidence format, coverage, order and cutoff as part of the canonical state check.

New workflows begin at revision 0 with an evidence cutoff of 1. State commands emit diagnostics in version 1.1. The planning command retains its version 1.0 contract.

## Compatibility

`status` can read an existing E24 version 1.0 workflow without changing its bytes or response version. The first successful transition upgrades it atomically to version 1.1 and sets the evidence cutoff to the revision being committed. Earlier history entries are preserved without adding references. Every newly recorded pass requires complete evidence, including the first write to a legacy workflow.
