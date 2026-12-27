# ADR-0042 — Isolated execution of a workflow role

Status — Proposed execution contract (E34), with internal admission implemented in E35. No executor or supported host yet.

## Scope and trust

The [E33 demonstration](../../README.md#run-the-manual-workflow-with-hello-api) tracks work performed outside the workflow. Keep the [plan](0034-workflow-plan.md) at 1.0, manual state at 1.0–1.5 and the [report](0041-workflow-report.md) at 1.0. Existing permission arrays stay empty. [MCP](0006-mcp-boundary.md#workflow-snapshot) stays read-only. A manual `running` event gives no information about process launches. Never infer outcomes, resource use, approvals or missing evidence from old history.

Require a new, explicitly enabled workflow with a distinct versioned format before any execution. Reject manual snapshots as launch requests. Keep the operator, local supervisor, isolation backend and their private storage trusted. Treat the worker, inputs, descendants, output and project files as untrusted. A compromised host or operator is outside this boundary.

Start with one fixed, offline test program for the `analyst` role. It exercises containment only. Run an immutable, verified copy with fixed arguments and an approved input over stdin. Allow only its read-only runtime and bounded standard streams. Deny arbitrary commands, shell or path lookup, workspace and workflow access, writable files, inherited environment or handles, credentials, devices, desktop, host IPC, network including loopback, privilege changes and access to unrelated processes. Never resolve evidence or artifact IDs. Publication, deployment, destructive actions and paid services remain unavailable and require separate human approval before any future integration.

## Admission and limits

Require a single-use, expiring local operator grant bound to workflow identity, expected revision, selected role, next attempt, program and input digests, capabilities and exact policy version and limits. Verify the same bytes at launch. A plan, a retry, a review, worker output or an MCP request cannot supply consent. Reject missing, stale, changed or replayed grants.

Proposed ceilings for a small deterministic fixture are engineering choices pending measurement. Apply each limit to the entire attempt, including detached descendants.

| Resource | Ceiling and accounting |
| --- | --- |
| Elapsed time | 10 seconds on a monotonic clock from reservation, including setup and output draining |
| CPU | 2 seconds of user plus system CPU time summed over all threads, including exited children. A rate quota alone is insufficient. |
| Memory | 64 MiB aggregate live memory, including shared allocations charged to the worker |
| Tasks | 4 thread starts in total, including the initial thread and every child process's threads |
| I/O | 64 KiB input, 64 KiB combined stdout and stderr counted as raw bytes, zero writable disk bytes |
| Cleanup | 2 seconds to confirm teardown after stop, with no extra execution allowance |
| Supervisor | 64 KiB input, 16 KiB combined output buffers, 4 KiB total audit storage per attempt. Reject concurrent starts without queuing. |
| Models and cost | Zero model calls, tokens and external spend |

Allow one live attempt per supervisor and one per workflow. Keep the [three-attempt limit](0037-workflow-retry.md) per role and one launch per attempt. Never reset budgets on resume. A trusted operator may tighten positive ceilings before authorization. Reject invalid values, overflow, unknown fields and requests above policy. Increasing a ceiling or adding a capability requires a reviewed policy revision, measurements and new consent. Workflow modes cannot relax limits.

## Supervision and recovery

**Reservation.** Verify every isolation and accounting control on the specific host. Refuse unsupported or degraded backends without host fallback. Under the writer lock, replay and recheck consent, revision, active workflow, role selection, passed dependencies and free attempt. Reserve space for controls, outcome and recovery. A refusal leaves workflow and attempts unchanged.

**Start.** Atomically consume the grant, assign a unique run ID and record the attempt as `running` from `pending` or, on explicit retry, directly from `failed`. Manual `retry` remains tracking only. Serialize launch with controls so a prior stop prevents launch. Release the lock during execution. Confine the tree before the first worker instruction. An independent guard must enforce termination even if the supervisor dies. Drain both streams concurrently without blocking deadlines or controls. Discard content and stop on the first excess byte.

**Stop.** On timeout, limit breach, containment loss, worker failure or an accepted stop request, revoke execution and completion rights and order immediate forced termination of the whole tree before attempting to persist the stop. Reap children, close streams, discard private resources and verify containment is empty. A root exit with live descendants fails. Record cleanup separately from the initiating cause. Until cleanup is verified, block result publication, reassignment, resume, retry and new launches on the affected workflow and supervisor, including after restart. Keep cancellation and inspection available. An explicit cancellation may commit with cleanup pending if the guard cannot confirm termination.

**Races.** Serialize completion, pause and cancel under the same lock with revision and run ID checks. Whichever decision wins excludes conflicting results for that run. A stop invalidates completion even if the stop record fails to persist. Reject stale or duplicate results. At the deadline or after any breach, even exit zero fails.

- A [pause](0038-workflow-pause.md) preserves role state and attempts. If it wins against an unfinished run, stop that run. After confirmed cleanup, resume restores the active workflow. Record the interrupted attempt as failed before further role work. A pause after committed success preserves pending review.
- A [cancel](0039-workflow-cancel.md) is terminal, including from pause. Preserve role states and report teardown only in the supervisor audit. Neither control reports successful teardown without confirmation. No control relaunches work.
- Only a committed clean completion and verified final cleanup for the current run leave the role `running` and eligible for independent review. Require an active workflow and a separate operator transition with [evidence for every gate](0036-workflow-evidence.md) to mark it `passed`. Reject a manual pass after failure or interruption. [Artifact references](0040-workflow-artifacts.md) remain optional.

**Recovery.** Failed launches after reservation, execution failures and uncertain outcomes consume the attempt. Reconcile them as failures while active before allowing an explicit retry with fresh consent. After a crash, reconcile the reservation against the original containment identity. Never relaunch an uncertain run or target a reused process ID. Block progress on inconsistent storage or missing audit data.

Keep a bounded, private supervisor audit outside worker control. Record only generated IDs for workflow, run and grant, role, revision, attempt, policy, effective limits, approved digests, measured counters, outcome code and cleanup status. Mark unavailable measurements unknown. Exclude raw input, output, environment, arguments, paths, secrets and grant material from logs, errors and reports. An audit entry conveys no gate approval.

## Implementation and acceptance

E35 implements a pure [internal admission check](../../crates/aion-cli/src/workflow/admission.rs) over supplied state, grant, policy, host capabilities and time. It returns a decision and a stable refusal code. The unit tests use synthetic inputs. Grant issuance and consumption, workflow writes, verification of actual host controls and process launch belong to a future supervisor. A positive decision alone cannot authorize a later launch.

E36 proposes [atomic reservation and recovery](0043-workflow-reservation.md) for the supervisor. The design keeps grant consumption, both slots, the workflow event and the attempt audit in one commit. It adds no execution path.

E35 covers the admission and compatibility row. The remaining tests require an isolated disposable runner. Collect redacted evidence for each backend, host and architecture before enabling it.

| Test | Required observation |
| --- | --- |
| Admission and compatibility | Accept only the eligible fixture within budget. Reject manual versions 1.0–1.5, invalid grants, excess limits, wrong role, unmet dependency, fourth attempt, busy, paused, canceled, stale or full state and missing controls. Existing CLI and MCP reports stay identical. |
| Containment | Verify a clean fixture and denied file, environment, IPC, network and privilege probes. No host change or leaked sentinel. |
| Exhaustion | Exercise sleep, CPU spin, memory pressure, child creation and both output streams at and beyond limits. Verify cause, bounded supervisor memory and zero surviving descendants. |
| Races and recovery | Race duplicate starts, exit, timeout, pause and cancel. Interrupt the supervisor around launch and commit. Inject storage and cleanup failures. Verify at most one launch, no late pass, no automatic retry and no workflow mutation after cancellation. |
| Review and audit | Verify redaction, independent evidence, interrupted resume and fresh consent on retry. Exit zero alone never opens a dependent role. |

The fixture leaves [M5](../../AION/plano/29_ROADMAP.md) partial. Coordinated role work, real deliverables and approval of external actions still need separate demonstrations.
