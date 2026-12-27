use super::*;

struct Case<'a> {
    state: State<'a>,
    request: Request<'a>,
    policy: Policy<'a>,
    host: Host<'a>,
}

fn fixture<'a>() -> Case<'a> {
    let policy = Policy {
        version: 1,
        program_digest: [1; 32],
        capabilities: &["read_only_runtime", "bounded_stdio"],
        limits: Limits {
            elapsed_ms: 10_000,
            cpu_ms: 2_000,
            memory_bytes: 64 * 1024 * 1024,
            thread_starts: 4,
            input_bytes: 65_536,
            combined_output_bytes: 65_536,
            cleanup_ms: 2_000,
            supervisor_input_bytes: 65_536,
            supervisor_buffer_bytes: 16_384,
            audit_bytes: 4_096,
            writable_bytes: 0,
            model_calls: 0,
            tokens: 0,
            external_spend: 0,
        },
    };
    let state = State {
        format: FIXTURE_FORMAT,
        enabled: true,
        workflow_id: NonZeroU128::MIN,
        revision: 7,
        workflow: WorkflowStatus::Active,
        role: "analyst",
        selected: true,
        dependencies_passed: true,
        status: RoleStatus::Pending,
        attempts: 0,
        workflow_slot: Slot::Free,
        storage_consistent: true,
        has_capacity: true,
    };
    let request = Request {
        workflow_id: state.workflow_id,
        revision: state.revision,
        role: state.role,
        start: Start::First,
        attempt: 1,
        input_digest: [2; 32],
        input_bytes: 65_536,
        policy,
    };
    let host = Host {
        supervisor_slot: Slot::Free,
        backend_ready: true,
        verified: REQUIRED,
    };
    Case {
        state,
        request,
        policy,
        host,
    }
}

impl Case<'_> {
    fn check(&self, grant: Grant<'_>, now_ms: u64) -> Result<(), Refusal> {
        admit(
            &self.state,
            &self.request,
            &self.policy,
            &self.host,
            grant,
            now_ms,
        )
    }

    fn with_approval(&self, approved: &Request<'_>) -> Result<(), Refusal> {
        self.check(
            Grant::UnusedOperator {
                approved,
                issued_ms: 10,
                expires_ms: 20,
            },
            15,
        )
    }

    fn approved(&self) -> Result<(), Refusal> {
        self.with_approval(&self.request)
    }
}

#[test]
fn requires_an_enabled_execution_workflow_and_consistent_current_storage() {
    for format in ["1.0", "1.1", "1.2", "1.3", "1.4", "1.5", "", "fixture-v2"] {
        let mut case = fixture();
        case.state.format = format;
        assert_eq!(case.approved(), Err(Refusal::Disabled));
    }
    let mut case = fixture();
    case.state.enabled = false;
    assert_eq!(case.approved(), Err(Refusal::Disabled));
    let mut case = fixture();
    case.state.storage_consistent = false;
    assert_eq!(case.approved(), Err(Refusal::Inconsistent));
    let mut case = fixture();
    case.state.workflow_id = NonZeroU128::MAX;
    assert_eq!(case.approved(), Err(Refusal::Stale));
    let mut case = fixture();
    case.state.revision += 1;
    assert_eq!(case.approved(), Err(Refusal::Stale));
    let mut case = fixture();
    case.state.has_capacity = false;
    assert_eq!(case.approved(), Err(Refusal::Full));
    let mut case = fixture();
    case.state.revision = u64::MAX;
    case.request.revision = u64::MAX;
    assert_eq!(case.approved(), Err(Refusal::Full));
}

#[test]
fn requires_active_workflow_and_free_slots_at_both_levels() {
    let mut case = fixture();
    case.state.workflow = WorkflowStatus::Paused;
    assert_eq!(case.approved(), Err(Refusal::Paused));
    case.state.workflow = WorkflowStatus::Canceled;
    assert_eq!(case.approved(), Err(Refusal::Canceled));
    for (slot, reason) in [
        (Slot::Busy, Refusal::Busy),
        (Slot::CleanupPending, Refusal::CleanupPending),
    ] {
        let mut case = fixture();
        case.state.workflow_slot = slot;
        let expected = Err(reason);
        assert_eq!(case.approved(), expected);
        case.state.workflow_slot = Slot::Free;
        case.host.supervisor_slot = slot;
        assert_eq!(case.approved(), expected);
    }
}

#[test]
fn requires_the_selected_analyst_and_passed_dependencies() {
    let mut case = fixture();
    case.request.role = "architect";
    assert_eq!(case.approved(), Err(Refusal::Role));
    case.state.role = "architect";
    assert_eq!(case.approved(), Err(Refusal::Role));
    let mut case = fixture();
    case.state.selected = false;
    assert_eq!(case.approved(), Err(Refusal::Role));
    let mut case = fixture();
    case.state.dependencies_passed = false;
    assert_eq!(case.approved(), Err(Refusal::Dependency));
}

#[test]
fn only_first_start_or_next_explicit_retry_after_failure_is_eligible() {
    use RoleStatus::*;
    let mut case = fixture();
    assert_eq!(case.approved(), Ok(()));
    let first = case.request;
    for status in [Running, Blocked, Passed, Failed, Skipped] {
        case.state.status = status;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
    }
    case.request.start = Start::Retry;
    for status in [Pending, Failed] {
        case.state.status = status;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
    }
    for attempts in [1, 2] {
        case.state.attempts = attempts;
        case.state.status = Failed;
        case.request.attempt = attempts + 1;
        assert_eq!(case.approved(), Ok(()));
        assert_eq!(case.with_approval(&first), Err(Refusal::ChangedGrant));
        case.request.start = Start::First;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
        case.state.status = Pending;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
        case.request.start = Start::Retry;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
    }
    case.state.status = Failed;
    for attempt in [0, 1, 2, 4, u8::MAX] {
        case.request.attempt = attempt;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
    }
    case.request.attempt = 4;
    for attempts in [3, u8::MAX] {
        case.state.attempts = attempts;
        assert_eq!(case.approved(), Err(Refusal::Attempt));
    }
}

#[test]
fn requires_unused_operator_consent_within_a_half_open_time_window() {
    let case = fixture();
    assert_eq!(case.check(Grant::Missing, 15), Err(Refusal::MissingGrant));
    assert_eq!(
        case.check(Grant::Unverified, 15),
        Err(Refusal::UnverifiedGrant)
    );
    assert_eq!(case.check(Grant::Consumed, 15), Err(Refusal::Replay));
    let check = |issued_ms, expires_ms, now| {
        case.check(
            Grant::UnusedOperator {
                approved: &case.request,
                issued_ms,
                expires_ms,
            },
            now,
        )
    };
    assert_eq!(check(10, 20, 10), Ok(()));
    assert_eq!(check(10, 20, 19), Ok(()));
    for now in [9, 20, 21] {
        assert_eq!(check(10, 20, now), Err(Refusal::GrantTime));
    }
    assert_eq!(check(10, 10, 10), Err(Refusal::GrantTime));
    assert_eq!(check(20, 10, 15), Err(Refusal::GrantTime));
    assert_eq!(check(1, u64::MAX, u64::MAX - 12_000), Ok(()));
    for remaining in [11_999, 9_999] {
        assert_eq!(
            check(1, u64::MAX, u64::MAX - remaining),
            Err(Refusal::DeadlineOverflow)
        );
    }
}

#[test]
fn changing_any_approved_field_invalidates_consent() {
    let case = fixture();
    let edits: &[fn(&mut Request<'_>)] = &[
        |r| r.workflow_id = NonZeroU128::MAX,
        |r| r.revision += 1,
        |r| r.role = "architect",
        |r| r.start = Start::Retry,
        |r| r.attempt += 1,
        |r| r.input_digest[0] ^= 1,
        |r| r.input_bytes -= 1,
        |r| r.policy.program_digest[0] ^= 1,
        |r| r.policy.capabilities = &["network"],
        |r| r.policy.version += 1,
        |r| r.policy.limits.cpu_ms -= 1,
    ];
    for change in edits {
        let mut approved = case.request;
        change(&mut approved);
        assert_eq!(case.with_approval(&approved), Err(Refusal::ChangedGrant));
    }
}

#[test]
fn matching_grant_cannot_replace_the_fixture_or_relax_policy() {
    let mut case = fixture();
    case.request.policy.program_digest[0] ^= 1;
    assert_eq!(case.approved(), Err(Refusal::Policy));
    let mut case = fixture();
    case.policy.limits.elapsed_ms -= 1;
    assert_eq!(case.approved(), Err(Refusal::Policy));
    let mut case = fixture();
    case.policy.version += 1;
    case.request.policy = case.policy;
    assert_eq!(case.approved(), Err(Refusal::Policy));
    for capabilities in [
        &[][..],
        &["read_only_runtime"][..],
        &["read_only_runtime", "bounded_stdio", "network"][..],
    ] {
        let mut case = fixture();
        case.policy.capabilities = capabilities;
        case.request.policy = case.policy;
        assert_eq!(case.approved(), Err(Refusal::Policy));
    }
}

#[test]
fn tightened_limits_require_exact_new_consent() {
    let mut case = fixture();
    let previous = case.request;
    case.policy.limits.elapsed_ms = 5_000;
    case.policy.limits.memory_bytes = 32 * 1024 * 1024;
    case.request.policy = case.policy;
    assert_eq!(case.with_approval(&previous), Err(Refusal::ChangedGrant));
    assert_eq!(case.approved(), Ok(()));
}

#[test]
fn enforces_every_ceiling_even_with_matching_policy_and_consent() {
    type Field = fn(&mut Limits) -> &mut u64;
    let positive: &[Field] = &[
        |l| &mut l.elapsed_ms,
        |l| &mut l.cpu_ms,
        |l| &mut l.memory_bytes,
        |l| &mut l.thread_starts,
        |l| &mut l.input_bytes,
        |l| &mut l.combined_output_bytes,
        |l| &mut l.cleanup_ms,
        |l| &mut l.supervisor_input_bytes,
        |l| &mut l.supervisor_buffer_bytes,
        |l| &mut l.audit_bytes,
    ];
    let forbidden: &[Field] = &[
        |l| &mut l.writable_bytes,
        |l| &mut l.model_calls,
        |l| &mut l.tokens,
        |l| &mut l.external_spend,
    ];
    for field in positive.iter().chain(forbidden) {
        let mut case = fixture();
        case.request.input_bytes = 1;
        let max = *field(&mut case.policy.limits);
        for value in [max + 1, u64::MAX] {
            *field(&mut case.policy.limits) = value;
            case.request.policy = case.policy;
            assert_eq!(case.approved(), Err(Refusal::Limits));
        }
        if max > 0 {
            *field(&mut case.policy.limits) = 0;
            case.request.policy = case.policy;
            assert_eq!(case.approved(), Err(Refusal::Limits));
            *field(&mut case.policy.limits) = 1;
            case.request.policy = case.policy;
            assert_eq!(case.approved(), Ok(()));
        }
    }
}

#[test]
fn input_must_fit_both_budgets() {
    for (worker, supervisor) in [(65_536, 65_536), (100, 200), (200, 100)] {
        let mut case = fixture();
        case.policy.limits.input_bytes = worker;
        case.policy.limits.supervisor_input_bytes = supervisor;
        case.request.policy = case.policy;
        case.request.input_bytes = worker.min(supervisor);
        assert_eq!(case.approved(), Ok(()));
        case.request.input_bytes += 1;
        assert_eq!(case.approved(), Err(Refusal::Input));
    }
}

#[test]
fn unsupported_backend_or_any_missing_control_refuses_admission() {
    let mut case = fixture();
    case.host.backend_ready = false;
    assert_eq!(case.approved(), Err(Refusal::Controls));
    for missing in 0..REQUIRED.len() {
        let mut controls = REQUIRED.to_vec();
        controls.remove(missing);
        let mut case = fixture();
        case.host.verified = &controls;
        assert_eq!(case.approved(), Err(Refusal::Controls));
    }
}
