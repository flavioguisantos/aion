//! ADR-0042 preflight over synthetic facts. No I/O, grant consumption or reservation.

use super::{ANALYST, state::MAX_ATTEMPTS};
use std::num::NonZeroU128;

// Internal tag only. Manual snapshots and unknown formats are never eligible.
pub(super) const FIXTURE_FORMAT: &str = "fixture-v1";
const CAPABILITIES: &[&str] = &["read_only_runtime", "bounded_stdio"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Limits {
    pub elapsed_ms: u64,
    pub cpu_ms: u64,
    pub memory_bytes: u64,
    pub thread_starts: u64,
    pub input_bytes: u64,
    pub combined_output_bytes: u64,
    pub cleanup_ms: u64,
    pub supervisor_input_bytes: u64,
    pub supervisor_buffer_bytes: u64,
    pub audit_bytes: u64,
    pub writable_bytes: u64,
    pub model_calls: u64,
    pub tokens: u64,
    pub external_spend: u64,
}

impl Limits {
    fn valid(&self) -> bool {
        (1..=10_000).contains(&self.elapsed_ms)
            && (1..=2_000).contains(&self.cpu_ms)
            && (1..=64 * 1024 * 1024).contains(&self.memory_bytes)
            && (1..=4).contains(&self.thread_starts)
            && (1..=65_536).contains(&self.input_bytes)
            && (1..=65_536).contains(&self.combined_output_bytes)
            && (1..=2_000).contains(&self.cleanup_ms)
            && (1..=65_536).contains(&self.supervisor_input_bytes)
            && (1..=16_384).contains(&self.supervisor_buffer_bytes)
            && (1..=4_096).contains(&self.audit_bytes)
            && self.writable_bytes == 0
            && self.model_calls == 0
            && self.tokens == 0
            && self.external_spend == 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Policy<'a> {
    pub version: u8,
    pub program_digest: [u8; 32],
    pub capabilities: &'a [&'a str],
    pub limits: Limits,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Start {
    First,
    Retry,
}

// The operator approves this entire value, including the effective policy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Request<'a> {
    pub workflow_id: NonZeroU128,
    pub revision: u64,
    pub role: &'a str,
    pub start: Start,
    pub attempt: u8,
    pub input_digest: [u8; 32],
    pub input_bytes: u64,
    pub policy: Policy<'a>,
}

// Only the trusted operator store may supply an unused, verified local grant.
pub(super) enum Grant<'a> {
    Missing,
    Unverified,
    Consumed,
    UnusedOperator {
        approved: &'a Request<'a>,
        issued_ms: u64,
        expires_ms: u64,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WorkflowStatus {
    Active,
    Paused,
    Canceled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RoleStatus {
    Pending,
    Failed,
    Running,
    Blocked,
    Passed,
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Free,
    Busy,
    CleanupPending,
}

// A supervisor must derive these facts from replay and private storage.
pub(super) struct State<'a> {
    pub format: &'a str,
    pub enabled: bool,
    pub workflow_id: NonZeroU128,
    pub revision: u64,
    pub workflow: WorkflowStatus,
    pub role: &'a str,
    pub selected: bool,
    pub dependencies_passed: bool,
    pub status: RoleStatus,
    pub attempts: u8,
    pub workflow_slot: Slot,
    pub storage_consistent: bool,
    // Includes the reservation, controls, outcome and recovery records.
    pub has_capacity: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    VerifiedProgramAndInput,
    ConfinementBeforeStart,
    ReadOnlyRuntime,
    NoInheritedAccess,
    NoHostAccess,
    NoNetworkOrIpc,
    NoPrivilegeChanges,
    MonotonicDeadline,
    TreeCpuTime,
    TreeMemory,
    TotalThreadStarts,
    BoundedInput,
    CombinedOutput,
    BoundedSupervisor,
    IndependentTreeTermination,
    TimedVerifiedCleanup,
}

pub(super) const REQUIRED: &[Control] = &[
    Control::VerifiedProgramAndInput,
    Control::ConfinementBeforeStart,
    Control::ReadOnlyRuntime,
    Control::NoInheritedAccess,
    Control::NoHostAccess,
    Control::NoNetworkOrIpc,
    Control::NoPrivilegeChanges,
    Control::MonotonicDeadline,
    Control::TreeCpuTime,
    Control::TreeMemory,
    Control::TotalThreadStarts,
    Control::BoundedInput,
    Control::CombinedOutput,
    Control::BoundedSupervisor,
    Control::IndependentTreeTermination,
    Control::TimedVerifiedCleanup,
];

pub(super) struct Host<'a> {
    pub supervisor_slot: Slot,
    pub backend_ready: bool,
    pub verified: &'a [Control],
}

impl Host<'_> {
    pub(super) fn verified(&self) -> bool {
        self.backend_ready
            && REQUIRED
                .iter()
                .all(|control| self.verified.contains(control))
    }
}

// Stable internal reason codes carry no request, grant or host details.
#[derive(Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Refusal {
    Disabled = 1,
    Inconsistent = 2,
    Stale = 3,
    Paused = 4,
    Canceled = 5,
    Full = 6,
    Busy = 7,
    CleanupPending = 8,
    Role = 9,
    Dependency = 10,
    Attempt = 11,
    Policy = 12,
    Limits = 13,
    Input = 14,
    Controls = 15,
    MissingGrant = 16,
    UnverifiedGrant = 17,
    Replay = 18,
    GrantTime = 19,
    ChangedGrant = 20,
    DeadlineOverflow = 21,
}

impl State<'_> {
    fn eligible(&self, request: &Request<'_>) -> Result<(), Refusal> {
        if self.format != FIXTURE_FORMAT || !self.enabled {
            return Err(Refusal::Disabled);
        }
        if !self.storage_consistent {
            return Err(Refusal::Inconsistent);
        }
        if request.workflow_id != self.workflow_id || request.revision != self.revision {
            return Err(Refusal::Stale);
        }
        match self.workflow {
            WorkflowStatus::Paused => return Err(Refusal::Paused),
            WorkflowStatus::Canceled => return Err(Refusal::Canceled),
            WorkflowStatus::Active => {}
        }
        if !self.has_capacity || self.revision == u64::MAX {
            return Err(Refusal::Full);
        }
        if !self.selected || self.role != ANALYST || request.role != self.role {
            return Err(Refusal::Role);
        }
        if !self.dependencies_passed {
            return Err(Refusal::Dependency);
        }
        if self.attempts >= MAX_ATTEMPTS || request.attempt != self.attempts + 1 {
            return Err(Refusal::Attempt);
        }
        match (self.status, request.start, self.attempts) {
            (RoleStatus::Pending, Start::First, 0) | (RoleStatus::Failed, Start::Retry, 1..) => {
                Ok(())
            }
            _ => Err(Refusal::Attempt),
        }
    }
}

/// The trusted policy pins the fixture and effective limits after any operator
/// reductions. The supervisor supplies verified controls, both slots, replayed
/// state, grant status and monotonic time independently of external input.
/// Success is advisory. Recheck under the lock before consuming a grant.
pub(super) fn admit(
    state: &State<'_>,
    request: &Request<'_>,
    policy: &Policy<'_>,
    host: &Host<'_>,
    grant: Grant<'_>,
    now_ms: u64,
) -> Result<(), Refusal> {
    state.eligible(request)?;
    for slot in [state.workflow_slot, host.supervisor_slot] {
        match slot {
            Slot::Busy => return Err(Refusal::Busy),
            Slot::CleanupPending => return Err(Refusal::CleanupPending),
            Slot::Free => {}
        }
    }
    if policy.version != 1 || policy.capabilities != CAPABILITIES || request.policy != *policy {
        return Err(Refusal::Policy);
    }
    let limits = &policy.limits;
    if !limits.valid() {
        return Err(Refusal::Limits);
    }
    if request.input_bytes > limits.input_bytes.min(limits.supervisor_input_bytes) {
        return Err(Refusal::Input);
    }
    if !host.verified() {
        return Err(Refusal::Controls);
    }
    let (approved, issued_ms, expires_ms) = match grant {
        Grant::Missing => return Err(Refusal::MissingGrant),
        Grant::Unverified => return Err(Refusal::UnverifiedGrant),
        Grant::Consumed => return Err(Refusal::Replay),
        Grant::UnusedOperator {
            approved,
            issued_ms,
            expires_ms,
        } => (approved, issued_ms, expires_ms),
    };
    if !(issued_ms..expires_ms).contains(&now_ms) {
        return Err(Refusal::GrantTime);
    }
    if request != approved {
        return Err(Refusal::ChangedGrant);
    }
    now_ms
        .checked_add(limits.elapsed_ms)
        .and_then(|stop| stop.checked_add(limits.cleanup_ms))
        .ok_or(Refusal::DeadlineOverflow)?;
    Ok(())
}

#[cfg(test)]
mod tests;
