//! ADR-0043 executable model. Typed, synthetic inputs only. No storage, clock,
//! lock, guard, real credentials, worker, or external interface.
//!
//! A call models one serialized decision. Only the original volatile launcher
//! can cross the preparation and release boundaries. A generation restored
//! after fencing can explain history but can never recreate that launcher.

use super::{
    ANALYST, ROLES,
    admission::{
        self, FIXTURE_FORMAT, Grant, Host, Policy, REQUIRED, Request, RoleStatus, Slot, State,
        WorkflowStatus,
    },
    state::{MAX_ATTEMPTS, MAX_BYTES, MAX_HISTORY, valid_reference},
};
use std::num::{NonZeroU64, NonZeroU128};

mod decisions;
mod replay;
#[cfg(test)]
mod tests;

type Id = NonZeroU128;
type Approval = Request<'static>;
type Evidence = [&'static str; 2];

// Each allocating transaction uses its generation as the next unique ID.
// Replaced grants leave gaps. IDs from another supervisor never alias ours.
fn id(scope: NonZeroU64, generation: u64) -> Id {
    Id::new((u128::from(scope.get()) << 64) | u128::from(generation)).unwrap()
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Consent {
    id: Id,
    session: Id,
    approved: Approval,
    issued_ms: u64,
    expires_ms: u64,
}

impl Consent {
    fn grant(&self) -> Grant<'_> {
        Grant::UnusedOperator {
            approved: &self.approved,
            issued_ms: self.issued_ms,
            expires_ms: self.expires_ms,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ticket {
    workflow: Id,
    revision: u64,
    run: Option<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Identity {
    owner: Id,
    run: Id,
    guard: Id,
    tree: Id, // The run ID names the containment within the guard.
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    Recheck,
    Deadline,
    Breach,
    Failure,
    Pause,
    Cancel,
    OwnerLoss,
    Uncertain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Open,
    Stopped(Cause),
    Clean,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cleanup {
    Pending,
    Verified,
}

// One fixed, redacted record. The fixture always uses the analyst. Unknown
// measurements stay explicit. No raw data, credentials, times or guard IDs.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Audit {
    workflow: Id,
    run: Id,
    grant: Id,
    revision: u64,
    attempt: u8,
    policy: Policy<'static>,
    input_digest: [u8; 32],
    measured: Option<[u64; 6]>,
    prepared: bool,
    outcome: Outcome,
    cleanup: Cleanup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Attempt {
    audit: Audit,
    spent: Consent,
    reserved_ms: u64,
    deadline_ms: u64,
    identity: Option<Identity>,
    // Guard times are in the original session. Recovery never starts a clock.
    stop_ms: Option<u64>,
    cleanup_by_ms: Option<u64>,
    stopped_at: Option<u64>,
    reconciled_at: Option<u64>,
}

impl Attempt {
    fn reserved(run: Id, spent: Consent, now: u64) -> Self {
        let request = spent.approved;
        Self {
            audit: Audit {
                workflow: request.workflow_id,
                run,
                grant: spent.id,
                revision: request.revision + 1,
                attempt: request.attempt,
                policy: request.policy,
                input_digest: request.input_digest,
                measured: None,
                prepared: false,
                outcome: Outcome::Open,
                cleanup: Cleanup::Pending,
            },
            spent,
            reserved_ms: now,
            // Admission checked arithmetic through the last cleanup deadline.
            deadline_ms: now + request.policy.limits.elapsed_ms,
            identity: None,
            stop_ms: None,
            cleanup_by_ms: None,
            stopped_at: None,
            reconciled_at: None,
        }
    }

    fn stop(&mut self, cause: Cause, now: Option<u64>, generation: u64) {
        if self.audit.outcome == Outcome::Open {
            self.audit.outcome = Outcome::Stopped(cause);
            self.stopped_at = Some(generation);
            self.stop_ms = now.map(|ms| ms.min(self.deadline_ms));
            self.cleanup_by_ms = self
                .stop_ms
                .map(|ms| ms + self.audit.policy.limits.cleanup_ms);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    Start(Id),
    Pause,
    Resume,
    Cancel,
    Fail,
    Review(Evidence),
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Event {
    revision: u64,
    generation: u64,
    change: Change,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Snapshot {
    workflow: WorkflowStatus,
    role: RoleStatus,
    attempts: u8,
    revision: u64,
}

impl Snapshot {
    const INITIAL: Self = Self {
        workflow: WorkflowStatus::Active,
        role: RoleStatus::Pending,
        attempts: 0,
        revision: 0,
    };

    fn apply(&mut self, change: Change) -> Result<()> {
        use WorkflowStatus::*;
        match (self.workflow, change) {
            (Active | Paused, Change::Cancel) => self.workflow = Canceled,
            (Active, Change::Pause) => self.workflow = Paused,
            (Paused, Change::Resume) => self.workflow = Active,
            (Active, Change::Start(_))
                if matches!(self.role, RoleStatus::Pending | RoleStatus::Failed)
                    && self.attempts < MAX_ATTEMPTS =>
            {
                self.role = RoleStatus::Running;
                self.attempts += 1;
            }
            (Active, Change::Fail) if self.role == RoleStatus::Running => {
                self.role = RoleStatus::Failed
            }
            (Active, Change::Review(refs))
                if self.role == RoleStatus::Running
                    && refs.len() == ROLES[0].gates.len()
                    && refs.into_iter().all(valid_reference) =>
            {
                self.role = RoleStatus::Passed;
            }
            _ => return Err(Error::Invalid),
        }
        self.revision += 1;
        Ok(())
    }

    fn admission(self, workflow_id: Id, workflow_slot: Slot, has_capacity: bool) -> State<'static> {
        let analyst = &ROLES[0];
        State {
            format: FIXTURE_FORMAT,
            enabled: true,
            workflow_id,
            revision: self.revision,
            workflow: self.workflow,
            role: analyst.id,
            selected: analyst.id == ANALYST && analyst.flag.is_none(),
            dependencies_passed: analyst.depends_on.is_empty(),
            status: self.role,
            attempts: self.attempts,
            workflow_slot,
            storage_consistent: true,
            has_capacity,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Workflow {
    id: Id,
    format: &'static str,
    snapshot: Snapshot,
    events: Vec<Event>,
    attempts: Vec<Attempt>,
    grant: Option<Consent>,
    slot: Option<Id>,
}

impl Workflow {
    fn ticket(&self) -> Ticket {
        Ticket {
            workflow: self.id,
            revision: self.snapshot.revision,
            run: self.attempts.last().map(|a| a.audit.run),
        }
    }

    fn append(&mut self, generation: u64, change: Change) -> Result<()> {
        self.snapshot.apply(change)?;
        self.events.push(Event {
            revision: self.snapshot.revision,
            generation,
            change,
        });
        self.grant = None;
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Store {
    format: &'static str,
    scope: NonZeroU64,
    generation: u64,
    // The only commits allowed to disappear from the retained ID set are
    // discarded grants and sessions no longer referenced by any attempt.
    retired_ids: u64,
    session: Id,
    workflows: Vec<Workflow>,
    slot: Option<Id>,
}

impl Store {
    fn index(&self, ticket: Ticket) -> Result<usize> {
        self.workflows
            .iter()
            .position(|w| w.ticket() == ticket)
            .ok_or(Error::Stale)
    }

    fn next(&self) -> Result<Self> {
        let mut next = self.clone();
        next.generation = self.generation.checked_add(1).ok_or(Error::Full)?;
        Ok(next)
    }

    fn allocated(&self) -> Id {
        id(self.scope, self.generation)
    }

    fn retire(&mut self, count: u64) -> Result<()> {
        self.retired_ids = self.retired_ids.checked_add(count).ok_or(Error::Full)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Error {
    Invalid,
    Stale,
    Full,
    Refused(admission::Refusal),
    Locked,
    NoSession,
    Aborted,
    Quarantined,
    Stopped,
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy)]
enum Write {
    Commit,
    Abort,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Reserved,
    Prepared,
    Armed,
    Released,
}

#[derive(Clone, Copy)]
struct Launcher {
    ticket: Ticket,
    phase: Phase,
    identity: Option<Identity>,
}

#[derive(Clone, Copy)]
enum Guard {
    Unreachable,
    RootExited(Identity),
    TreeAndResourcesEmpty(Identity),
}

struct Supervisor {
    policy: Policy<'static>,
    capacity: replay::Capacity,
    scope: NonZeroU64,
    head: u64,
    store: Store,
    // This candidate is inaccessible until a synthetic fenced read resolves
    // an uncertain write to exactly the old or the new complete generation.
    pending: Option<Store>,
    quarantined: bool,
    clock: Option<u64>,
    launcher: Option<Launcher>,
    termination_order: Option<Identity>,
    revoked: Option<(Cause, Option<u64>)>,
}

impl Supervisor {
    fn new(scope: NonZeroU64, policy: Policy<'static>) -> Self {
        Self {
            policy,
            scope,
            capacity: replay::Capacity::default(),
            head: 1,
            store: Store {
                format: "supervisor-v1",
                scope,
                generation: 1,
                retired_ids: 0,
                session: id(scope, 1),
                workflows: vec![],
                slot: None,
            },
            pending: None,
            quarantined: false,
            clock: Some(0),
            launcher: None,
            termination_order: None,
            revoked: None,
        }
    }

    fn check(&self) -> Result<()> {
        if self.quarantined {
            return Err(Error::Quarantined);
        }
        self.store
            .validate(self.scope, self.head, &self.policy, self.capacity)
    }

    fn unlocked(&self) -> Result<()> {
        self.check()?;
        if self.launcher.is_some_and(|l| l.phase != Phase::Released) {
            return Err(Error::Locked);
        }
        Ok(())
    }

    fn commit(&mut self, next: Store, write: Write) -> Result<()> {
        let generation = self.head.checked_add(1).ok_or(Error::Full)?;
        next.validate(self.scope, generation, &self.policy, self.capacity)?;
        match write {
            Write::Abort => Err(Error::Aborted),
            Write::Unknown => {
                self.pending = Some(next);
                self.lose_owner();
                Err(Error::Quarantined)
            }
            Write::Commit => {
                self.head = generation;
                self.store = next;
                if self.store.slot.is_none() {
                    self.revoked = None;
                    self.launcher = None;
                }
                Ok(())
            }
        }
    }

    // Emergency revocation is independent of writer availability and storage.
    fn revoke(&mut self, cause: Cause) {
        if let Some(launcher) = self.launcher.take() {
            self.termination_order = launcher.identity;
            self.revoked = Some((cause, self.clock));
        }
    }

    fn lose_owner(&mut self) {
        self.revoke(Cause::OwnerLoss);
        self.revoked = None;
        self.quarantined = true;
        self.clock = None;
    }

    fn recover(&mut self, fenced: bool, proven: Option<u64>) -> Result<()> {
        if !self.quarantined || !fenced || proven.is_none() {
            return Err(Error::Quarantined);
        }
        let generation = proven.unwrap();
        if generation == self.head {
            self.store
                .validate(self.scope, self.head, &self.policy, self.capacity)?;
        } else {
            let next = self.pending.as_ref().ok_or(Error::Quarantined)?;
            if self.head.checked_add(1) != Some(generation) {
                return Err(Error::Quarantined);
            }
            next.validate(self.scope, generation, &self.policy, self.capacity)?;
            self.store = self.pending.take().unwrap();
            self.head = generation;
        }
        self.pending = None;
        self.quarantined = false;
        // Prepared attempts are always treated as possibly released.
        if let Some(attempt) = self
            .store
            .workflows
            .iter()
            .find(|w| w.slot.is_some())
            .and_then(|w| w.attempts.last())
        {
            self.termination_order = attempt.identity;
        }
        Ok(())
    }

    fn new_session(&mut self, now: u64, write: Write) -> Result<()> {
        self.unlocked()?;
        if self.clock.is_some() {
            return Err(Error::Invalid);
        }
        let mut next = self.store.next()?;
        let retained = next
            .workflows
            .iter()
            .flat_map(|w| &w.attempts)
            .any(|a| a.spent.session == next.session);
        let mut discarded = u64::from(!retained);
        next.session = next.allocated();
        for workflow in &mut next.workflows {
            discarded += u64::from(workflow.grant.take().is_some());
        }
        next.retire(discarded)?;
        self.commit(next, write)?;
        self.clock = Some(now);
        Ok(())
    }

    fn sample(&mut self, now: u64) -> Result<()> {
        if now < self.clock.ok_or(Error::NoSession)? {
            self.lose_owner();
            return Err(Error::Quarantined);
        }
        self.clock = Some(now);
        Ok(())
    }

    fn create(&mut self, write: Write) -> Result<Ticket> {
        self.unlocked()?;
        let mut next = self.store.next()?;
        let workflow = Workflow {
            id: next.allocated(),
            format: FIXTURE_FORMAT,
            snapshot: Snapshot::INITIAL,
            events: vec![],
            attempts: vec![],
            grant: None,
            slot: None,
        };
        let ticket = workflow.ticket();
        next.workflows.push(workflow);
        self.commit(next, write)?;
        Ok(ticket)
    }

    // Models a new trusted operator decision. Only the generated ID is returned.
    fn issue(&mut self, approved: Approval, now: u64, expires_ms: u64, write: Write) -> Result<Id> {
        self.unlocked()?;
        self.sample(now)?;
        let mut next = self.store.next()?;
        let consent = Consent {
            id: next.allocated(),
            session: next.session,
            approved,
            issued_ms: now,
            expires_ms,
        };
        let workflow = next
            .workflows
            .iter_mut()
            .find(|w| w.id == approved.workflow_id)
            .ok_or(Error::Stale)?;
        replay::eligible(workflow.snapshot, workflow.id, &self.policy, &consent, now)
            .map_err(Error::Refused)?;
        if workflow.grant.replace(consent).is_some() {
            next.retire(1)?;
        }
        self.commit(next, write)?;
        Ok(consent.id)
    }

    fn slot(&self, slot: Option<Id>) -> Slot {
        match slot {
            None => Slot::Free,
            Some(run) if self.launcher.is_some_and(|l| l.ticket.run == Some(run)) => Slot::Busy,
            Some(_) => Slot::CleanupPending,
        }
    }

    fn reserve(
        &mut self,
        generation: u64,
        request: Approval,
        grant: Id,
        host: &Host<'_>,
        now: u64,
        write: Write,
    ) -> Result<Ticket> {
        self.unlocked()?;
        if generation != self.head {
            return Err(Error::Stale);
        }
        self.sample(now)?;
        let mut next = self.store.next()?;
        let run = next.allocated();
        let i = self
            .store
            .workflows
            .iter()
            .position(|w| w.id == request.workflow_id)
            .ok_or(Error::Stale)?;
        let current = &self.store.workflows[i];
        let spent = current
            .grant
            .filter(|g| g.id == grant && g.session == self.store.session)
            .ok_or(Error::Stale)?;
        let workflow = &mut next.workflows[i];
        // Stage only the stored, previously validated approval. Compute the
        // full remaining budget before admission and before consuming it.
        now.checked_add(spent.approved.policy.limits.elapsed_ms)
            .ok_or(Error::Refused(admission::Refusal::DeadlineOverflow))?;
        workflow.append(next.generation, Change::Start(run))?;
        workflow.attempts.push(Attempt::reserved(run, spent, now));
        workflow.slot = Some(run);
        next.slot = Some(run);
        let has_capacity = self.capacity.fits(&next);
        admission::admit(
            &current
                .snapshot
                .admission(current.id, self.slot(current.slot), has_capacity),
            &request,
            &self.policy,
            &Host {
                supervisor_slot: self.slot(self.store.slot),
                ..*host
            },
            spent.grant(),
            now,
        )
        .map_err(Error::Refused)?;
        let ticket = next.workflows[i].ticket();
        self.commit(next, write)?;
        self.launcher = Some(Launcher {
            ticket,
            phase: Phase::Reserved,
            identity: None,
        });
        Ok(ticket)
    }
}
