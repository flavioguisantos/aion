# ADR-0041 — Read-only workflow report

Status — Accepted for experimental manual tracking (E30–E31)

## Decision

`aion workflow report DIR` prints a deterministic JSON summary of the committed workflow. A reviewer can inspect each role's results without matching numbered references in the history to descriptions in the plan. Use `aion workflow status DIR` for the complete snapshot and event sequence.

Both commands use the same [snapshot validation and replay](0035-workflow-state.md#storage-and-recovery). The report reads only `workflow.json` in the trusted local directory. It takes no writer lock, leaves staging files untouched and never upgrades the snapshot. It runs no agents, grants no permissions and treats references as opaque IDs. The operator remains responsible for reviewing the underlying material.

## Report version 1.0

The [output schema](../../schemas/workflow-report.schema.json) sets `scope` to `workflow.report` and `schema_version` to `1.0`. It includes `manual_only: true` and an empty `permissions` array. The [plan](0034-workflow-plan.md) and [state](0040-workflow-artifacts.md) keep their existing formats.

- `state_schema_version` and `revision` identify the source format and committed revision.
- `workflow_state` is `active`, `paused` or `canceled`. Pausing or canceling preserves the last recorded state of each role.
- `roles` contains all nine roles in plan order. Each entry carries the role ID, selection, state, [attempt count](0037-workflow-retry.md) and the revision at which the role passed. Until then, `passed_revision` is `null`. Skipped roles have zero attempts and empty lists.
- `gates` and `deliverables` follow plan order. Each item includes its one-based `index`, planned `description` and the corresponding evidence or artifact `reference` from the role's pass event. An absent ID is `null`. An unlinked deliverable keeps its position.

For example, the analyst in the [CLI walkthrough](../../README.md#plan-and-track-an-agent-workflow) has this entry.

```json
{
  "role": "analyst",
  "selected": true,
  "state": "passed",
  "attempts": 1,
  "passed_revision": 2,
  "gates": [
    {"index": 1, "description": "Each requirement has a testable outcome.", "reference": "acceptance-review"},
    {"index": 2, "description": "Critical questions are resolved.", "reference": "decisions-log"}
  ],
  "deliverables": [
    {"index": 1, "description": "Use cases", "reference": null},
    {"index": 2, "description": "Acceptance criteria", "reference": "criteria-v1"},
    {"index": 3, "description": "Open questions", "reference": null}
  ]
}
```

## Compatibility and errors

The reader accepts state versions 1.0 through 1.5. Replay reconstructs attempts even before version 1.2 and supplies `active` before version 1.3. Passes recorded in version 1.0 keep their revision and have null evidence references, including after an upgrade. The [evidence cutoff](0036-workflow-evidence.md) still applies during validation. Versions before 1.5 have no artifact references.

Diagnostics use the report scope and version and omit the roles. Invalid arguments return exit 2 with `E-USAGE-001` before storage access. An invalid snapshot or history returns exit 1 with `E-WORKFLOW-STATE`. Storage access errors return exit 3 with `E-WORKFLOW-IO`.

## MCP access

The [read-only adapter](0006-mcp-boundary.md#workflow-snapshot) exposes this same report only when launched with `--workflow ABSOLUTE_DIRECTORY`. It validates the captured bytes once before accepting requests and serves that revision until restart. An invalid workflow prevents MCP startup with exit 3 and a generic message. CLI diagnostics remain local.
