use super::*;
use Change::{Cancel, Pause, Resume, Review};
use Guard::{RootExited, TreeAndResourcesEmpty as Empty, Unreachable};
use Write::{Abort, Commit, Unknown};
use admission::{Limits, Refusal, Start};

const REVIEW: Change = Review(["criteria.1", "questions.2"]);

fn model() -> Supervisor {
    Supervisor::new(
        NonZeroU64::MIN,
        Policy {
            version: 1,
            program_digest: [1; 32],
            capabilities: &["read_only_runtime", "bounded_stdio"],
            limits: Limits {
                elapsed_ms: 100,
                cpu_ms: 50,
                memory_bytes: 65536,
                thread_starts: 2,
                input_bytes: 1024,
                combined_output_bytes: 1024,
                cleanup_ms: 10,
                supervisor_input_bytes: 1024,
                supervisor_buffer_bytes: 512,
                audit_bytes: replay::AUDIT_BYTES,
                writable_bytes: 0,
                model_calls: 0,
                tokens: 0,
                external_spend: 0,
            },
        },
    )
}

fn host() -> Host<'static> {
    Host {
        supervisor_slot: Slot::Free,
        backend_ready: true,
        verified: REQUIRED,
    }
}

fn approval(s: &Supervisor, ticket: Ticket, attempt: u8) -> Approval {
    Approval {
        workflow_id: ticket.workflow,
        revision: ticket.revision,
        role: ANALYST,
        start: if attempt == 1 {
            Start::First
        } else {
            Start::Retry
        },
        attempt,
        input_digest: [2; 32],
        input_bytes: 256,
        policy: s.policy,
    }
}

fn issued() -> (Supervisor, Approval, Id) {
    let mut s = model();
    let ticket = s.create(Commit).unwrap();
    let request = approval(&s, ticket, 1);
    let grant = s.issue(request, 10, 200, Commit).unwrap();
    (s, request, grant)
}

fn reserved() -> (Supervisor, Ticket, Approval) {
    let (mut s, request, grant) = issued();
    let ticket = s
        .reserve(s.head, request, grant, &host(), 10, Commit)
        .unwrap();
    (s, ticket, request)
}

fn launched() -> (Supervisor, Ticket, Identity) {
    let (mut s, ticket, request) = reserved();
    let identity = s.prepare(ticket, Commit).unwrap();
    s.arm(ticket, identity).unwrap();
    s.release(ticket, identity, &request, &host(), 12, Commit)
        .unwrap();
    (s, ticket, identity)
}

fn first(s: &Supervisor) -> &Workflow {
    &s.store.workflows[0]
}

fn slots(s: &Supervisor, expected: Slot) {
    assert_eq!(s.store.slot, first(s).slot);
    assert_eq!(s.slot(s.store.slot), expected);
    s.check().unwrap();
}

#[test]
fn only_the_current_private_grant_and_generation_can_commit() {
    let (mut s, request, old) = issued();
    let stale = s.head;
    let grant = s.issue(request, 11, 20, Commit).unwrap();
    let before = s.store.clone();
    let foreign = id(NonZeroU64::new(2).unwrap(), s.head);
    for (generation, token) in [(stale, grant), (s.head, old), (s.head, foreign)] {
        assert_eq!(
            s.reserve(generation, request, token, &host(), 11, Commit),
            Err(Error::Stale)
        );
    }
    let mut other = request;
    other.input_digest[0] ^= 1;
    assert_eq!(
        s.reserve(s.head, other, grant, &host(), 11, Commit),
        Err(Error::Refused(Refusal::ChangedGrant))
    );
    let broken = Host {
        verified: &[],
        ..host()
    };
    assert_eq!(
        s.reserve(s.head, request, grant, &broken, 11, Commit),
        Err(Error::Refused(Refusal::Controls))
    );
    assert_eq!(
        s.reserve(s.head, request, grant, &host(), 11, Abort),
        Err(Error::Aborted)
    );
    assert_eq!(
        s.reserve(s.head, request, grant, &host(), 20, Commit),
        Err(Error::Refused(Refusal::GrantTime))
    );
    assert!(s.store == before);
    slots(&s, Slot::Free);
}

#[test]
fn clock_regression_and_restart_require_a_new_session_and_new_consent() {
    let (mut s, request, grant) = issued();
    let head = s.head;
    assert_eq!(
        s.reserve(head, request, grant, &host(), 9, Commit),
        Err(Error::Quarantined)
    );
    assert_eq!(s.recover(false, Some(head)), Err(Error::Quarantined));
    s.recover(true, Some(head)).unwrap();
    assert_eq!(
        s.reserve(head, request, grant, &host(), 15, Commit),
        Err(Error::NoSession)
    );
    assert_eq!(s.issue(request, 0, 10, Commit), Err(Error::NoSession));
    s.new_session(0, Commit).unwrap();
    assert_eq!(
        s.reserve(s.head, request, grant, &host(), 0, Commit),
        Err(Error::Stale)
    );
    let fresh = s.issue(request, 0, 10, Commit).unwrap();
    assert_ne!(fresh, grant);
    s.reserve(s.head, request, fresh, &host(), 0, Commit)
        .unwrap();
}

#[test]
fn concurrent_starts_preserve_the_losing_workflow_and_both_slots() {
    let (mut s, request, grant) = issued();
    let second = s.create(Commit).unwrap();
    let other = approval(&s, second, 1);
    let token = s.issue(other, 10, 100, Commit).unwrap();
    let head = s.head;
    let ticket = s
        .reserve(head, request, grant, &host(), 10, Commit)
        .unwrap();
    assert_eq!(s.head, head + 1);
    assert_eq!(ticket.revision, 1);
    assert_eq!(first(&s).snapshot.attempts, 1);
    assert!(first(&s).grant.is_none());
    slots(&s, Slot::Busy);
    assert_eq!(
        s.reserve(s.head, other, token, &host(), 10, Commit),
        Err(Error::Locked)
    );
    let guard = s.prepare(ticket, Commit).unwrap();
    assert_eq!(s.control(ticket, Pause, 10, Commit), Err(Error::Locked));
    s.arm(ticket, guard).unwrap();
    s.release(ticket, guard, &request, &host(), 10, Commit)
        .unwrap();
    let before = s.store.clone();
    assert_eq!(
        s.reserve(s.head, request, grant, &host(), 10, Commit),
        Err(Error::Stale)
    );
    assert_eq!(
        s.reserve(s.head, other, token, &host(), 10, Commit),
        Err(Error::Refused(Refusal::Busy))
    );
    assert!(s.store == before);
    s.control(ticket, Cancel, 11, Commit).unwrap();
    let canceled = first(&s).ticket();
    assert_eq!(
        s.reserve(s.head, other, token, &host(), 11, Commit),
        Err(Error::Refused(Refusal::CleanupPending))
    );
    s.reconcile(canceled, Empty(guard), Commit).unwrap();
    s.reserve(s.head, other, token, &host(), 11, Commit)
        .unwrap();
}

#[test]
fn uncertain_reservation_requires_fenced_proof_of_one_complete_generation() {
    for committed in [false, true] {
        let (mut s, request, token) = issued();
        let old = s.store.clone();
        let head = s.head;
        assert_eq!(
            s.reserve(head, request, token, &host(), 10, Unknown),
            Err(Error::Quarantined)
        );
        assert_eq!(s.create(Commit), Err(Error::Quarantined));
        for proof in [None, Some(head - 1), Some(head + 2)] {
            assert_eq!(s.recover(true, proof), Err(Error::Quarantined));
        }
        assert_eq!(s.recover(false, Some(head + 1)), Err(Error::Quarantined));
        s.recover(true, Some(head + u64::from(committed))).unwrap();
        assert_eq!(s.recover(true, Some(head + 1)), Err(Error::Quarantined));
        if !committed {
            assert!(s.store == old);
            assert_eq!(
                s.reserve(head, request, token, &host(), 11, Commit),
                Err(Error::NoSession)
            );
            continue;
        }
        slots(&s, Slot::CleanupPending);
        let ticket = first(&s).ticket();
        assert_eq!(s.prepare(ticket, Commit), Err(Error::Stale));
        s.reconcile(ticket, Unreachable, Commit).unwrap();
        slots(&s, Slot::Free);
        assert_eq!(first(&s).snapshot.attempts, 1);
        assert_eq!(first(&s).events.len(), 2);
        assert!(first(&s).snapshot.role == RoleStatus::Failed);
        assert_eq!(s.reconcile(ticket, Unreachable, Commit), Err(Error::Stale));
    }
}

#[test]
fn preparation_ack_loss_distinguishes_no_tree_from_possible_release() {
    for committed in [false, true] {
        let (mut s, ticket, _) = reserved();
        let head = s.head;
        assert_eq!(s.prepare(ticket, Unknown), Err(Error::Quarantined));
        s.recover(true, Some(head + u64::from(committed))).unwrap();
        slots(&s, Slot::CleanupPending);
        if committed {
            let guard = first(&s).attempts[0].identity.unwrap();
            assert_eq!(s.termination_order, Some(guard));
            assert_eq!(s.arm(ticket, guard), Err(Error::Stale));
            assert_eq!(
                s.reconcile(ticket, Unreachable, Commit),
                Err(Error::Quarantined)
            );
            s.reconcile(ticket, Empty(guard), Commit).unwrap();
        } else {
            s.reconcile(ticket, Unreachable, Commit).unwrap();
        }
        slots(&s, Slot::Free);
    }
}

#[test]
fn setup_and_release_crashes_never_recreate_the_original_launcher() {
    for stage in 0..3 {
        let (mut s, ticket, request) = reserved();
        let guard = s.prepare(ticket, Commit).unwrap();
        if stage > 0 {
            s.arm(ticket, guard).unwrap();
        }
        if stage > 1 {
            s.release(ticket, guard, &request, &host(), 11, Commit)
                .unwrap();
        }
        s.lose_owner();
        s.recover(true, Some(s.head)).unwrap();
        s.new_session(0, Commit).unwrap();
        slots(&s, Slot::CleanupPending);
        assert_eq!(
            s.release(ticket, guard, &request, &host(), 12, Commit),
            Err(Error::Stale)
        );
        assert_eq!(
            s.finish(ticket, guard, None, Empty(guard), 12, Commit),
            Err(Error::Stale)
        );
        let foreign = Identity {
            tree: guard.owner,
            ..guard
        };
        let head = s.head;
        for probe in [Unreachable, RootExited(guard), Empty(foreign), Unreachable] {
            assert_eq!(s.reconcile(ticket, probe, Commit), Err(Error::Quarantined));
            assert_eq!(s.termination_order, Some(guard));
            assert_eq!(s.head, head);
        }
        s.reconcile(ticket, Empty(guard), Commit).unwrap();
        slots(&s, Slot::Free);
    }
}

#[test]
fn release_requires_armed_guard_current_bytes_controls_window_and_deadline() {
    for case in 0..5 {
        let (mut s, request, old) = issued();
        let token = if case == 0 {
            s.issue(request, 10, 11, Commit).unwrap()
        } else {
            old
        };
        let ticket = s
            .reserve(s.head, request, token, &host(), 10, Commit)
            .unwrap();
        let guard = s.prepare(ticket, Commit).unwrap();
        assert_eq!(
            s.release(ticket, guard, &request, &host(), 10, Commit),
            Err(Error::Stale)
        );
        s.arm(ticket, guard).unwrap();
        let mut observed = request;
        let mut facts = host();
        match case {
            1 => observed.input_digest[0] ^= 1,
            2 => observed.policy.program_digest[0] ^= 1,
            3 => facts.verified = &[],
            _ => {}
        }
        let time = if case == 4 { 110 } else { 11 };
        assert_eq!(
            s.release(ticket, guard, &observed, &facts, time, Commit),
            Err(Error::Stopped)
        );
        assert_eq!(
            s.release(ticket, guard, &request, &host(), time, Commit),
            Err(Error::Stale)
        );
        assert_eq!(s.termination_order, Some(guard));
        assert_eq!(first(&s).attempts[0].cleanup_by_ms, Some(time + 10));
        slots(&s, Slot::CleanupPending);
    }
}

#[test]
fn stale_or_foreign_messages_cannot_revoke_a_valid_owner_or_launch_twice() {
    let (mut s, ticket, guard) = launched();
    let before = s.store.clone();
    let request = first(&s).attempts[0].spent.approved;
    let foreign = Identity {
        tree: guard.owner,
        ..guard
    };
    assert_eq!(
        s.release(ticket, guard, &request, &host(), 13, Commit),
        Err(Error::Stale)
    );
    assert_eq!(
        s.finish(ticket, guard, None, Empty(foreign), 13, Commit),
        Err(Error::Stale)
    );
    assert_eq!(
        s.finish(ticket, foreign, None, Empty(guard), 13, Commit),
        Err(Error::Stale)
    );
    for stale in [
        Ticket {
            revision: 0,
            ..ticket
        },
        Ticket {
            run: Some(guard.owner),
            ..ticket
        },
    ] {
        assert_eq!(s.control(stale, Cancel, 13, Commit), Err(Error::Stale));
        assert_eq!(
            s.finish(stale, guard, None, Empty(guard), 13, Commit),
            Err(Error::Stale)
        );
    }
    assert_eq!(s.termination_order, None);
    assert!(s.store == before);
    s.finish(ticket, guard, None, Empty(guard), 13, Commit)
        .unwrap();
    assert_eq!(
        s.finish(ticket, guard, None, Empty(guard), 13, Commit),
        Err(Error::Stale)
    );
}

#[test]
fn failure_deadline_and_uncertain_teardown_stop_before_the_write() {
    for (time, failure, expected) in [
        (13, Some(Cause::Failure), Cause::Failure),
        (14, Some(Cause::Breach), Cause::Breach),
        (15, None, Cause::Uncertain),
        (110, None, Cause::Deadline),
        (111, None, Cause::Deadline),
    ] {
        let (mut s, ticket, guard) = launched();
        let proof = if time == 15 {
            RootExited(guard)
        } else {
            Empty(guard)
        };
        assert_eq!(
            s.finish(ticket, guard, failure, proof, time, Commit),
            Err(Error::Stopped)
        );
        let audit = first(&s).attempts[0].audit;
        assert_eq!(audit.outcome, Outcome::Stopped(expected));
        assert_eq!(audit.cleanup, Cleanup::Pending);
        assert_eq!(s.termination_order, Some(guard));
        assert_eq!(
            first(&s).attempts[0].cleanup_by_ms,
            Some(time.min(110) + 10)
        );
        assert_eq!(
            s.finish(ticket, guard, None, Empty(guard), 112, Commit),
            Err(Error::Stale)
        );
        assert_eq!(
            s.reconcile(ticket, Empty(guard), Abort),
            Err(Error::Aborted)
        );
        slots(&s, Slot::CleanupPending);
        s.reconcile(ticket, Empty(guard), Commit).unwrap();
        assert_eq!(first(&s).attempts[0].audit.outcome, audit.outcome);
        assert!(first(&s).snapshot.role == RoleStatus::Failed);
    }
}

#[test]
fn lost_stop_and_clock_regression_never_restore_result_rights() {
    for change in [Pause, Cancel] {
        for time in [11, 13] {
            let (mut s, ticket, guard) = launched();
            let before = s.store.clone();
            let result = s.control(ticket, change, time, Abort);
            if time == 11 {
                assert_eq!(result, Err(Error::Quarantined));
                s.recover(true, Some(s.head)).unwrap();
            } else {
                assert_eq!(result, Err(Error::Aborted));
            }
            assert_eq!(s.termination_order, Some(guard));
            assert!(s.store == before);
            slots(&s, Slot::CleanupPending);
            assert_eq!(
                s.finish(ticket, guard, None, Empty(guard), 15, Commit),
                Err(Error::Stale)
            );
            s.reconcile(ticket, Empty(guard), Commit).unwrap();
            assert!(first(&s).snapshot.role == RoleStatus::Failed);
        }
    }
}

#[test]
fn interrupted_resume_combines_two_events_while_cancel_is_terminal() {
    for cancel in [false, true] {
        let (mut s, ticket, guard) = launched();
        s.control(ticket, Pause, 13, Commit).unwrap();
        let paused = first(&s).ticket();
        assert_eq!(
            s.control(paused, Resume, 14, Commit),
            Err(Error::Quarantined)
        );
        assert_eq!(
            s.finish(ticket, guard, None, Empty(guard), 14, Commit),
            Err(Error::Stale)
        );
        if cancel {
            s.control(paused, Cancel, 14, Commit).unwrap();
        }
        let history = first(&s).events.clone();
        let current = first(&s).ticket();
        s.lose_owner();
        s.recover(true, Some(s.head)).unwrap();
        assert_eq!(
            s.reconcile(current, Unreachable, Commit),
            Err(Error::Quarantined)
        );
        s.reconcile(current, Empty(guard), Commit).unwrap();
        assert!(first(&s).events == history);
        assert_eq!(
            first(&s).attempts[0].audit.outcome,
            Outcome::Stopped(Cause::Pause)
        );
        assert!(first(&s).snapshot.role == RoleStatus::Running);
        if cancel {
            for change in [Pause, Resume, Cancel, REVIEW] {
                assert_eq!(s.control(current, change, 15, Commit), Err(Error::Invalid));
            }
            assert!(first(&s).events == history);
        } else {
            let head = s.head;
            s.control(current, Resume, 15, Commit).unwrap();
            assert_eq!(s.head, head + 1);
            let events = &first(&s).events;
            assert_eq!(events.len(), 4);
            assert!(events[2].change == Resume && events[3].change == Change::Fail);
            assert_eq!(events[2].generation, events[3].generation);
            assert!(first(&s).snapshot.role == RoleStatus::Failed);
        }
    }
}

#[test]
fn only_committed_clean_completion_survives_recovery_for_independent_review() {
    for committed in [false, true] {
        let (mut s, ticket, guard) = launched();
        let head = s.head;
        assert_eq!(
            s.finish(ticket, guard, None, Empty(guard), 13, Unknown),
            Err(Error::Quarantined)
        );
        assert_eq!(
            s.control(ticket, Cancel, 13, Commit),
            Err(Error::Quarantined)
        );
        s.recover(true, Some(head + u64::from(committed))).unwrap();
        if !committed {
            assert_eq!(
                s.control(ticket, REVIEW, 13, Commit),
                Err(Error::Quarantined)
            );
            s.reconcile(ticket, Empty(guard), Commit).unwrap();
            assert_eq!(
                s.control(first(&s).ticket(), REVIEW, 14, Commit),
                Err(Error::Invalid)
            );
            continue;
        }
        slots(&s, Slot::Free);
        assert_eq!(first(&s).ticket(), ticket);
        assert!(first(&s).snapshot.role == RoleStatus::Running);
        s.control(ticket, Pause, 14, Commit).unwrap();
        let paused = first(&s).ticket();
        assert_eq!(s.control(paused, REVIEW, 14, Commit), Err(Error::Invalid));
        s.control(paused, Resume, 15, Commit).unwrap();
        let active = first(&s).ticket();
        assert_eq!(active.revision, 3);
        assert_eq!(
            s.control(active, Review(["ok", ""]), 15, Commit),
            Err(Error::Invalid)
        );
        s.control(active, REVIEW, 15, Commit).unwrap();
        assert!(first(&s).snapshot.role == RoleStatus::Passed);
        assert_eq!(s.control(active, REVIEW, 15, Commit), Err(Error::Stale));
    }
}

#[test]
fn uncertain_cancellation_and_teardown_honor_the_durable_winner_only_once() {
    for canceled in [false, true] {
        for cleaned in [false, true] {
            let (mut s, ticket, guard) = launched();
            assert_eq!(
                s.control(ticket, Cancel, 15, Unknown),
                Err(Error::Quarantined)
            );
            s.recover(true, Some(s.head + u64::from(canceled))).unwrap();
            let current = first(&s).ticket();
            assert_eq!(current.revision, 1 + u64::from(canceled));
            assert_eq!(
                s.finish(ticket, guard, None, Empty(guard), 16, Commit),
                Err(Error::Stale)
            );
            assert_eq!(
                s.reconcile(current, Empty(guard), Unknown),
                Err(Error::Quarantined)
            );
            s.recover(true, Some(s.head + u64::from(cleaned))).unwrap();
            if !cleaned {
                slots(&s, Slot::CleanupPending);
                s.reconcile(current, Empty(guard), Commit).unwrap();
            }
            slots(&s, Slot::Free);
            let final_state = first(&s).snapshot;
            assert_eq!(final_state.revision, 2);
            assert_eq!(final_state.attempts, 1);
            if canceled {
                assert!(final_state.workflow == WorkflowStatus::Canceled);
                assert!(final_state.role == RoleStatus::Running);
            } else {
                assert!(final_state.workflow == WorkflowStatus::Active);
                assert!(final_state.role == RoleStatus::Failed);
            }
            assert_eq!(
                s.reconcile(first(&s).ticket(), Empty(guard), Commit),
                Err(Error::Stale)
            );
        }
    }
}

#[test]
fn retries_require_fresh_consent_for_each_of_three_attempts() {
    let mut s = model();
    let mut ticket = s.create(Commit).unwrap();
    let mut stale = ticket.workflow;
    for n in 1..=MAX_ATTEMPTS {
        let request = approval(&s, ticket, n);
        if n > 1 {
            let wrong = Approval {
                start: Start::First,
                ..request
            };
            assert_eq!(
                s.issue(wrong, 10, 200, Commit),
                Err(Error::Refused(Refusal::Attempt))
            );
        }
        let grant = s.issue(request, 10, 200, Commit).unwrap();
        assert_eq!(
            s.reserve(s.head, request, stale, &host(), 10, Commit),
            Err(Error::Stale)
        );
        let run = s
            .reserve(s.head, request, grant, &host(), 10, Commit)
            .unwrap();
        let guard = s.prepare(run, Commit).unwrap();
        s.arm(run, guard).unwrap();
        s.release(run, guard, &request, &host(), 10, Commit)
            .unwrap();
        assert_eq!(
            s.finish(run, guard, Some(Cause::Failure), Unreachable, 10, Commit),
            Err(Error::Stopped)
        );
        s.reconcile(run, Empty(guard), Commit).unwrap();
        stale = grant;
        ticket = first(&s).ticket();
        assert_eq!(first(&s).attempts.len(), n as usize);
        assert_eq!(ticket.revision, 2 * u64::from(n));
    }
    let fourth = approval(&s, ticket, 4);
    assert_eq!(
        s.issue(fourth, 10, 200, Commit),
        Err(Error::Refused(Refusal::Attempt))
    );
    assert_eq!(first(&s).snapshot.attempts, MAX_ATTEMPTS);
}

#[test]
fn exact_capacity_preserves_pause_resume_failure_or_review_and_cancel() {
    // One workflow cell, one attempt, and five events including evidence.
    let exact = 512 + 1024 + 5 * 192;
    for case in 0..7 {
        let (mut s, request, grant) = issued();
        s.capacity = replay::Capacity {
            store: 128 + exact,
            workflow: exact,
            transaction: 128 + exact,
            events: 5,
        };
        let mut remaining = 8;
        match case {
            0 => s.capacity.store -= 1,
            1 => s.capacity.transaction -= 1,
            2 => s.capacity.workflow -= 1,
            3 => s.capacity.events -= 1,
            4 => remaining -= 1,
            _ => {}
        }
        // Inject a near-exhausted generation counter without iterating to MAX.
        s.head = u64::MAX - remaining;
        s.store.retired_ids = s.head - s.store.generation;
        s.store.generation = s.head;
        let before = s.store.clone();
        let result = s.reserve(s.head, request, grant, &host(), 10, Commit);
        if case < 5 {
            assert_eq!(result, Err(Error::Refused(Refusal::Full)));
            assert!(s.store == before);
            continue;
        }
        let run = result.unwrap();
        let guard = s.prepare(run, Commit).unwrap();
        s.arm(run, guard).unwrap();
        s.release(run, guard, &request, &host(), 10, Commit)
            .unwrap();
        assert_eq!(s.create(Commit), Err(Error::Full));
        if case == 5 {
            s.finish(run, guard, None, Empty(guard), 11, Commit)
                .unwrap();
        }
        s.control(run, Pause, 12, Commit).unwrap();
        let paused = first(&s).ticket();
        if case == 6 {
            s.reconcile(paused, Empty(guard), Commit).unwrap();
        }
        s.control(paused, Resume, 13, Commit).unwrap();
        if case == 5 {
            s.control(first(&s).ticket(), REVIEW, 14, Commit).unwrap();
        }
        let ticket = first(&s).ticket();
        assert_eq!(s.control(ticket, Pause, 15, Commit), Err(Error::Full));
        s.control(ticket, Cancel, 16, Commit).unwrap();
        assert_eq!(first(&s).events.len(), 5);
    }
}

#[test]
fn audit_and_deadline_shortfalls_precede_consumption() {
    for audit_short in [false, true] {
        let mut s = model();
        if audit_short {
            s.policy.limits.audit_bytes -= 1;
        }
        let ticket = s.create(Commit).unwrap();
        let request = approval(&s, ticket, 1);
        let grant = s.issue(request, 0, u64::MAX, Commit).unwrap();
        let before = s.store.clone();
        let (now, refusal) = if audit_short {
            (0, Refusal::Full)
        } else {
            (u64::MAX - 109, Refusal::DeadlineOverflow)
        };
        assert_eq!(
            s.reserve(s.head, request, grant, &host(), now, Commit),
            Err(Error::Refused(refusal))
        );
        assert!(s.store == before);
    }
}

#[test]
fn lifetime_limits_and_generation_exhaustion_never_recycle_an_id() {
    let mut s = model();
    for _ in 0..16 {
        let ticket = s.create(Commit).unwrap();
        s.control(ticket, Cancel, 0, Commit).unwrap();
    }
    assert_eq!(s.create(Commit), Err(Error::Full));
    let mut s = model();
    let ticket = s.create(Commit).unwrap();
    s.store.retired_ids = u64::MAX - 1 - s.store.generation;
    s.store.generation = u64::MAX - 1;
    s.head = s.store.generation;
    assert_eq!(s.create(Commit), Err(Error::Full));
    s.control(ticket, Cancel, 0, Commit).unwrap();
    assert_eq!(s.head, u64::MAX);
    assert_eq!(s.create(Commit), Err(Error::Full));
}

#[test]
fn replay_rejects_inconsistent_authority_supervisor_wide() {
    let edits: &[fn(&mut Store)] = &[
        |s| s.generation -= 1,
        |s| s.retired_ids = u64::MAX,
        |s| {
            s.workflows.pop();
        },
        |s| s.format = "supervisor-v2",
        |s| s.workflows[0].format = "1.5",
        |s| s.workflows[0].snapshot.attempts = 0,
        |s| s.workflows[0].snapshot.role = RoleStatus::Passed,
        |s| s.workflows[0].snapshot.revision += 1,
        |s| s.workflows[0].events[0].revision += 1,
        |s| s.workflows[0].events[0].change = Change::Fail,
        |s| s.workflows[0].attempts.clear(),
        |s| s.workflows[0].attempts[0].spent.session = id(NonZeroU64::new(2).unwrap(), 1),
        |s| s.workflows[0].attempts[0].spent.approved.input_digest[0] ^= 1,
        |s| s.workflows[0].attempts[0].audit.attempt = 2,
        |s| s.workflows[0].attempts[0].audit.measured = Some([0; 6]),
        |s| s.workflows[0].attempts[0].identity = None,
        |s| s.workflows[0].attempts[0].deadline_ms += 1,
        |s| s.workflows[0].attempts[0].audit.outcome = Outcome::Clean,
        |s| s.workflows[0].attempts[0].audit.cleanup = Cleanup::Verified,
        |s| s.workflows[0].attempts[0].spent.id = s.workflows[0].id,
        |s| s.workflows[0].slot = None,
        |s| s.slot = None,
        |s| s.workflows[1].id = s.workflows[0].id,
    ];
    for edit in edits {
        let (mut s, _, _) = launched();
        let other = s.create(Commit).unwrap();
        edit(&mut s.store);
        let before = s.store.clone();
        assert_eq!(s.control(other, Cancel, 11, Commit), Err(Error::Invalid));
        assert!(s.store == before);
    }
}

#[test]
fn replay_requires_every_gate_and_atomic_interrupted_resume() {
    let (mut s, ticket, guard) = launched();
    s.finish(ticket, guard, None, Empty(guard), 12, Commit)
        .unwrap();
    s.control(ticket, REVIEW, 13, Commit).unwrap();
    s.store.workflows[0].events[1].change = Review(["ok", "../invalid"]);
    assert_eq!(s.check(), Err(Error::Invalid));

    let (mut s, ticket, guard) = launched();
    s.control(ticket, Pause, 13, Commit).unwrap();
    let paused = first(&s).ticket();
    s.reconcile(paused, Empty(guard), Commit).unwrap();
    s.control(paused, Resume, 14, Commit).unwrap();
    let workflow = &mut s.store.workflows[0];
    workflow.events.pop();
    workflow.snapshot.revision -= 1;
    workflow.snapshot.role = RoleStatus::Running;
    assert_eq!(s.check(), Err(Error::Invalid));
}

#[test]
fn retired_ids_account_only_for_discarded_grants_and_unreferenced_sessions() {
    let (mut s, request, _) = issued();
    s.issue(request, 11, 200, Commit).unwrap();
    assert_eq!(s.store.retired_ids, 1);
    s.lose_owner();
    s.recover(true, Some(s.head)).unwrap();
    s.new_session(0, Commit).unwrap();
    assert_eq!(s.store.retired_ids, 3);
    s.issue(request, 1, 200, Commit).unwrap();
    s.control(first(&s).ticket(), Pause, 2, Commit).unwrap();
    assert_eq!(s.store.retired_ids, 4);
    assert!(first(&s).grant.is_none());
    s.store.retired_ids -= 1;
    assert_eq!(s.check(), Err(Error::Invalid));

    let (mut s, _, _) = launched();
    s.lose_owner();
    s.recover(true, Some(s.head)).unwrap();
    s.new_session(0, Commit).unwrap();
    assert_eq!(s.store.retired_ids, 0);
    s.store.retired_ids = 1;
    assert_eq!(s.check(), Err(Error::Invalid));

    let (mut s, _, _) = issued();
    s.store.workflows[0].grant = None;
    assert_eq!(s.check(), Err(Error::Invalid));
}
