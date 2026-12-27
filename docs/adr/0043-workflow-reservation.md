# ADR-0043 — Reserving and recovering a supervised attempt

Status — Proposed for M5 (E36), with an internal synthetic model (E37).

## Authority and replay

Apply [ADR-0042](0042-workflow-execution.md) to a newly enabled `fixture-v1` workflow and its fixed `analyst` program. Keep one private `supervisor-v1` store for **all** workflows of a supervisor. Keep it outside the workspace, worker and MCP boundary. [Manual state](0035-workflow-state.md) versions 1.0–1.5, the plan, CLI and report stay unchanged. Never import a manual history or infer consent, execution, cleanup or gate evidence from it.

One transaction covers the supervisor identity, generation, ID counters, common slot, workflows, grants and attempt records. There is no second writable copy in `workflow.json`, an audit log or a grant file. A stable supervisor-wide exclusive lock serializes all writers, including issuance, launch, controls, review and recovery across processes. Reject contended starts without queuing. Fence previous owners before taking over. Independent emergency termination must never wait for this lock or for storage.

Under the lock, validate the latest durable generation before every decision. Replay each fixed plan from active revision zero. Check consecutive events, selection, dependencies, attempts, controls, evidence and the reconstructed snapshot. Match every start to exactly one attempt and spent grant ID, every live or unresolved run to both slots, and each outcome to its legal phase and workflow events. Reject unknown versions or fields, duplicate IDs, gaps, foreign ownership, missing records, overflow and inconsistent totals. Block the whole supervisor on invalid authority. Never reset it, restore an older generation or reconstruct a grant from an audit entry.

## Bounds and consent

Proposed fixture limits are 16 workflows for the lifetime of the store, 256 events and 64 KiB of state per workflow, three attempt records per analyst and one outstanding grant per workflow. Cap the complete logical store at 2 MiB including indexes and control metadata. Require bounded transaction and recovery space on the backend. Retain all workflow and attempt records for the life of the store.

Use generated IDs scoped to the supervisor with checked, increasing counters. Only the current private grant slot can authorize its exact [E35 request](../../crates/aion-cli/src/workflow/admission.rs). Issuance requires fresh operator consent. Replacement permanently invalidates the previous ID. Reject absent, old or foreign IDs even for identical requests. Never wrap counters, recycle a namespace or accept a caller's copy as authority.

Bind issuance to the current supervisor session and its trusted monotonic clock. Require `issued_ms <= now_ms < expires_ms` at admission and release. Loss of the owner, restart, reboot, clock regression or uncertain continuity permanently invalidates that session's grants. Require a fresh session ID before new issuance. Never compare times across sessions or restart a deadline. An already reserved attempt remains spent.

Compute `has_capacity` before consuming anything. Bound the entire encoded audit per attempt, including framing, all updates and recovery, by the approved `audit_bytes` (at most 4 KiB). Use one fixed record with monotonic phase, outcome and cleanup updates. Keep only [permitted audit fields](0042-workflow-execution.md#supervision-and-recovery), with unknown measurements explicit. Keep operational identities and deadlines private. Duplicate callbacks and repeated unresolved probes append nothing.

Reserve the worst-case encoded bytes, events, counter increments and transaction space for preparation, stop, outcome, recovery, pause, resume, failure or review with evidence, and terminal cancellation. Protect outstanding reservations across all workflows on every write. A pause must leave room for resume and any required failure. Keep cancellation possible even after those writes. Refuse optional changes or starts if any budget, including a tightened audit limit, cannot cover the remaining path.

## Commit and launch

1. Recheck [admission](0042-workflow-execution.md#admission-and-limits) under the lock using replay, both slots, the operator grant, verified controls, immutable bytes, policy and a fresh time sample. Start elapsed time at that sample. Storage and setup time count. Check arithmetic through the latest possible cleanup deadline. Cleanup time starts at stop.
2. In one conditional commit against the current generation and workflow revision, clear the grant slot, allocate a unique run ID, claim both slots and create the `reserved` record with owner, deadline and initial audit. Retain the spent ID and immutable approved request, clock session and validity window as private control data separate from the redacted audit. These fields serve only to verify this run. Append one `pending → running` event or an explicit `failed → running` retry. Increment attempt and workflow revision once. Every transaction increments the store generation once. Only workflow events increment the workflow revision.
3. Before creating resources, durably change `reserved` to `prepared` with unique guard and containment identities bound to the owner and run. Only the original owner in this uninterrupted launch section may proceed. Keep the lock through preparation and release. Arm the independent guard before creating the confined tree. It owns the tree, enforces deadlines and kills the tree on owner loss. Require an independently verifiable account of any resources created under the prepared identity.
4. Recheck the current run, revision, active state, session, original grant window, remaining time, approved bytes and controls. The guard may release the confined program **once**. Drop the lock during execution. A failed recheck consumes the attempt without launch. Any ambiguity after preparation means the worker may have started. Never repeat release, even if its acknowledgment is lost.

Require atomic, isolated commits that survive process and host crashes. Recovery must distinguish the complete old generation from the complete new one, excluding rollback and any later commit of an abandoned write. A visible write, rename or client acknowledgment alone cannot establish durability. A backend without these guarantees is unsupported.

## Decisions and recovery

Serialize completion and controls against the current workflow revision and run ID. Reject stale, foreign or duplicate messages without changing state or targeting a process. Only the original live owner can submit a clean result with guard confirmation of timely, breach-free completion and verified final cleanup. Commit that result and free both slots together. The role stays `running` pending [independent review](0036-workflow-evidence.md). Passing requires an active workflow and separate evidence for every gate.

On a stop, including a pause or cancellation that wins against an unfinished run, irrevocably revoke the owner's ability to release or complete the run and order immediate tree termination **before** persisting the decision. Invalidate the live owner's authority locally even if the guard cannot acknowledge the order or the write fails. Owner loss also destroys that authority. Recovery cannot recreate it. Record the initiating cause separately from cleanup.

Both slots are `Busy` from reservation and `CleanupPending` on unresolved stop, owner loss or uncertain teardown, even if recovery must derive this from a stranded reservation. Keep inspection and cancellation available on consistent storage. Forbid result publication, reuse, resume and retry until teardown is verified and durably reconciled. Free both slots together with that proof. For a paused or canceled workflow, limit reconciliation to private records.

- A winning pause preserves roles and attempts. After verified cleanup, resume an interrupted workflow with two events in one transaction, first resume and then failure. A pause after committed clean completion preserves pending review.
- [Cancellation](0039-workflow-cancel.md) from active or paused preserves roles and attempts and closes workflow history permanently. If the guard is unreachable, commit cancellation with cleanup pending. Reject success and keep both slots quarantined across restarts. Only private teardown and slot bookkeeping may follow. A failed control write cannot be reported as accepted.
- Reconcile other unsuccessful or uncertain attempts as `failed` while active after confirmed cleanup. Release both slots atomically with reconciliation. Require a new operator grant and explicit retry within the three-attempt limit.

## Failure matrix and verification

| Interruption or conflict | Required observation |
| --- | --- |
| Refusal or proven abort before reservation | No consumption, attempt, revision change, slot claim or launch. Recheck eligibility on any new request. |
| Unknown commit result at any step | Suspend progress. Fence the writer and recover the durable generation. Apply a committed decision exactly once. If no decision can be proved, keep quarantined. Never blindly retry or refund. |
| Lost reservation acknowledgment or crash before preparation | A committed reservation counts. The absence of preparation proves no tree could exist. Reconcile failure without launching. |
| Crash during setup, release, execution or before a durable result | Resolve the original guard and containment identity. Stop and verify the entire tree and resources. A PID, root exit, missing handle or elapsed deadline alone proves nothing. Never signal a foreign tree. |
| Stop write lost, cleanup times out or identity is ambiguous | Reject late success. Keep both slots unavailable until positive cleanup proof. A later probe cannot grant extra execution time. |
| Cancel while the guard is unreachable | Persist terminal cancellation without claiming teardown. Reject all launches on that supervisor until verified reconciliation. |
| Lost completion acknowledgment, competing control or repeated recovery | Honor the durable winner. Preserve clean review eligibility only for proven committed success. No second launch, duplicate event or post-cancel role change. |
| Duplicate starts, different workflows or capacity exhausted | At most one reservation wins the common slot. Losers consume nothing. Test exact limits, one byte short, counter exhaustion and stale grants across sessions. |

## Executable model (E37)

The [internal model](../../crates/aion-cli/src/workflow/reservation.rs) exercises the reservation and recovery rules over typed fixture values. It injects monotonic time samples, guard facts and commit outcomes. Tests can select a proven old or new generation after fencing and verify the resulting workflow history and slot ownership. A positive cleanup fact represents verification of the original containment and its resources. The model uses synthetic byte accounting for capacity checks.

The [storage proof protocol](0044-supervisor-storage-proof.md) defines how to test durable generations, writer fencing and encoded size bounds. Containment requires separate isolated verification before any host can run a worker.
