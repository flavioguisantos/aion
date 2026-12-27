//! Closed Rust types stand in for a strict decoder. The accounting below is
//! for a synthetic fixed-width representation, not Rust memory or disk usage.

use super::*;
use std::collections::BTreeSet;

const STORE_BYTES: usize = 2 * 1024 * 1024;
const WORKFLOWS: usize = 16;
// Padded cells include framing, indexes, metadata and the optional grant.
// The attempt cell includes the entire audit and all its in-place updates.
const HEADER: usize = 128;
const WORKFLOW: usize = 512;
const ATTEMPT: usize = 1024;
const EVENT: usize = 192; // Includes two gate references of up to 64 bytes.
// 3 IDs, revision, attempt, policy (fixed capability tag and 14 limits),
// both digests, 6 counters with presence, phase, outcome, cleanup and framing.
pub(super) const AUDIT_BYTES: u64 = 320;

#[derive(Clone, Copy)]
pub(super) struct Capacity {
    pub store: usize,
    pub transaction: usize,
    pub workflow: usize,
    pub events: usize,
}

impl Default for Capacity {
    fn default() -> Self {
        Self {
            store: STORE_BYTES,
            transaction: STORE_BYTES,
            workflow: MAX_BYTES,
            events: MAX_HISTORY,
        }
    }
}

impl Capacity {
    pub(super) fn fits(self, store: &Store) -> bool {
        if store.workflows.len() > WORKFLOWS {
            return false;
        }
        let mut bytes = HEADER;
        let mut writes = 0;
        for workflow in &store.workflows {
            if workflow.events.len() > MAX_HISTORY
                || workflow.attempts.len() > MAX_ATTEMPTS as usize
                || workflow
                    .attempts
                    .iter()
                    .any(|a| a.audit.policy.limits.audit_bytes < AUDIT_BYTES)
            {
                return false;
            }
            let snapshot = workflow.snapshot;
            // Preserve one terminal cancel, one pause/resume cycle on start,
            // and the outcome (including evidence). Subsequent optional
            // pauses must pay for their own resume. Count events separately
            // even where resume and failure can share a generation.
            let mut reserved = usize::from(snapshot.workflow != WorkflowStatus::Canceled);
            if snapshot.workflow == WorkflowStatus::Paused {
                reserved += 1;
            }
            if snapshot.workflow != WorkflowStatus::Canceled && snapshot.role == RoleStatus::Running
            {
                reserved += 1;
                if workflow
                    .events
                    .last()
                    .is_some_and(|e| matches!(e.change, Change::Start(_)))
                {
                    reserved += 2;
                }
            }
            writes += reserved;
            if let Some(a) = workflow.attempts.last()
                && a.reconciled_at.is_none()
            {
                writes += 1 + usize::from(a.stopped_at.is_none()) + usize::from(!a.audit.prepared);
            }
            let events = workflow.events.len() + reserved;
            let size = WORKFLOW + ATTEMPT * workflow.attempts.len() + EVENT * events;
            if events > self.events.min(MAX_HISTORY) || size > self.workflow.min(MAX_BYTES) {
                return false;
            }
            bytes += size;
        }
        bytes <= self.store.min(STORE_BYTES)
            && bytes <= self.transaction
            && store.generation.checked_add(writes as u64).is_some()
    }
}

// Structural eligibility at issue and replay. Host controls are checked
// separately at reservation and release, never established by history.
pub(super) fn eligible(
    snapshot: Snapshot,
    workflow: Id,
    policy: &Policy<'_>,
    consent: &Consent,
    now: u64,
) -> std::result::Result<(), admission::Refusal> {
    admission::admit(
        &snapshot.admission(workflow, Slot::Free, true),
        &consent.approved,
        policy,
        &Host {
            supervisor_slot: Slot::Free,
            backend_ready: true,
            verified: REQUIRED,
        },
        consent.grant(),
        now,
    )
}

fn require(condition: bool) -> Result<()> {
    condition.then_some(()).ok_or(Error::Invalid)
}

fn sequence(value: Id) -> u64 {
    value.get() as u64
}

impl Store {
    pub(super) fn validate(
        &self,
        scope: NonZeroU64,
        head: u64,
        policy: &Policy<'_>,
        capacity: Capacity,
    ) -> Result<()> {
        require(self.scope == scope && self.format == "supervisor-v1" && self.generation == head)?;
        if !capacity.fits(self) {
            return Err(Error::Full);
        }
        // Generations for replaced grants and old sessions need no retained
        // record. All retained transaction IDs must be unique and in range.
        let mut generations = BTreeSet::new();
        let mut sessions = BTreeSet::from([self.session]);
        let mut intervals = Vec::new();
        let mut slot = None;
        let mut previous = 0;
        for workflow in &self.workflows {
            require(workflow.format == FIXTURE_FORMAT && sequence(workflow.id) > previous)?;
            previous = sequence(workflow.id);
            require(workflow.id == id(scope, previous) && generations.insert(previous))?;
            workflow.replay(scope, policy, &mut generations)?;
            if workflow.slot.is_some() {
                require(slot.is_none())?;
                slot = workflow.slot;
            }
            for attempt in &workflow.attempts {
                intervals.push((sequence(attempt.audit.run), attempt.reconciled_at));
            }
            for consent in workflow
                .attempts
                .iter()
                .map(|a| a.spent)
                .chain(workflow.grant)
            {
                let number = sequence(consent.id);
                require(
                    consent.id == id(scope, number)
                        && generations.insert(number)
                        && consent.session < consent.id
                        && consent.session <= self.session,
                )?;
                sessions.insert(consent.session);
            }
            if let Some(grant) = workflow.grant {
                require(grant.session == self.session)?;
            }
        }
        for session in &sessions {
            let n = sequence(*session);
            require(*session == id(scope, n) && generations.insert(n))?;
        }
        for attempt in self.workflows.iter().flat_map(|w| &w.attempts) {
            let last_live = if attempt.audit.outcome == Outcome::Clean {
                attempt.reconciled_at.ok_or(Error::Invalid)?
            } else {
                sequence(attempt.audit.run)
            };
            require(
                sessions.range(..=id(scope, last_live)).next_back() == Some(&attempt.spent.session),
            )?;
        }
        intervals.sort_unstable();
        require(
            intervals
                .windows(2)
                .all(|w| w[0].1.is_some_and(|end| end < w[1].0)),
        )?;
        require(
            self.slot == slot
                && !generations.contains(&0)
                && self.retired_ids.checked_add(generations.len() as u64) == Some(head)
                && generations.last().is_some_and(|n| *n <= head),
        )
    }
}

impl Workflow {
    fn replay(
        &self,
        scope: NonZeroU64,
        policy: &Policy<'_>,
        generations: &mut BTreeSet<u64>,
    ) -> Result<()> {
        let mut snapshot = Snapshot::INITIAL;
        let mut current: Option<&Attempt> = None;
        let mut previous = sequence(self.id);
        for (index, event) in self.events.iter().enumerate() {
            let gen_id = event.generation;
            let resumed_failure = event.change == Change::Fail
                && index > 0
                && self.events[index - 1].change == Change::Resume
                && previous == gen_id;
            require(
                event.revision == snapshot.revision + 1
                    && (resumed_failure || (gen_id > previous && generations.insert(gen_id))),
            )?;
            match event.change {
                Change::Start(run) => {
                    let a = self
                        .attempts
                        .get(snapshot.attempts as usize)
                        .ok_or(Error::Invalid)?;
                    require(
                        run == id(scope, gen_id)
                            && previous < sequence(a.spent.id)
                            && a.spent.id < run,
                    )?;
                    eligible(snapshot, self.id, policy, &a.spent, a.reserved_ms)
                        .map_err(|_| Error::Invalid)?;
                    a.validate(run, scope, generations, &self.events)?;
                    current = Some(a);
                }
                Change::Fail => {
                    let a = current.ok_or(Error::Invalid)?;
                    require(
                        matches!(a.audit.outcome, Outcome::Stopped(_))
                            && a.reconciled_at.is_some_and(|done| {
                                if resumed_failure {
                                    done < gen_id
                                } else {
                                    done == gen_id
                                }
                            }),
                    )?;
                }
                Change::Review(_) => {
                    let a = current.ok_or(Error::Invalid)?;
                    require(
                        a.audit.outcome == Outcome::Clean
                            && a.reconciled_at.is_some_and(|done| done < gen_id),
                    )?;
                }
                Change::Pause | Change::Cancel | Change::Resume
                    if snapshot.role == RoleStatus::Running =>
                {
                    let a = current.ok_or(Error::Invalid)?;
                    if event.change == Change::Resume {
                        require(a.reconciled_at.is_some_and(|done| done < gen_id))?;
                        if matches!(a.audit.outcome, Outcome::Stopped(_)) {
                            require(self.events.get(index + 1).is_some_and(|next| {
                                next.generation == gen_id && next.change == Change::Fail
                            }))?;
                        }
                    } else if a.reconciled_at.is_none_or(|done| done >= gen_id) {
                        require(a.stopped_at.is_some_and(|stop| stop <= gen_id))?;
                    } else if snapshot.workflow == WorkflowStatus::Active {
                        require(a.audit.outcome == Outcome::Clean)?;
                    }
                }
                _ => {}
            }
            snapshot.apply(event.change)?;
            previous = gen_id;
        }
        require(snapshot == self.snapshot && snapshot.attempts as usize == self.attempts.len())?;
        let pending = current
            .filter(|a| a.reconciled_at.is_none())
            .map(|a| a.audit.run);
        require(self.slot == pending)?;
        if snapshot.workflow == WorkflowStatus::Active && snapshot.role == RoleStatus::Running {
            let a = current.ok_or(Error::Invalid)?;
            require(a.reconciled_at.is_none() || a.audit.outcome == Outcome::Clean)?;
        }
        if let Some(grant) = self.grant {
            require(sequence(grant.id) > previous)?;
            eligible(snapshot, self.id, policy, &grant, grant.issued_ms)
                .map_err(|_| Error::Invalid)?;
        }
        Ok(())
    }
}

impl Attempt {
    fn validate(
        &self,
        run: Id,
        scope: NonZeroU64,
        generations: &mut BTreeSet<u64>,
        events: &[Event],
    ) -> Result<()> {
        let mut expected = Self::reserved(run, self.spent, self.reserved_ms);
        let mut last = sequence(run);
        if self.audit.prepared {
            last = last.checked_add(1).ok_or(Error::Invalid)?;
            require(generations.insert(last))?;
            expected.identity = Some(Identity {
                owner: self.spent.session,
                run,
                guard: id(scope, last),
                tree: run,
            });
            expected.audit.prepared = true;
        }
        if let Outcome::Stopped(cause) = self.audit.outcome {
            let stop = self.stopped_at.ok_or(Error::Invalid)?;
            require(stop > last && (self.audit.prepared || cause == Cause::OwnerLoss))?;
            require(
                self.stop_ms
                    .is_none_or(|time| time >= self.reserved_ms && time <= self.deadline_ms),
            )?;
            require(self.stop_ms.is_some() || cause == Cause::OwnerLoss)?;
            if cause == Cause::Deadline {
                require(self.stop_ms == Some(self.deadline_ms))?;
            }
            // A failed control write can leave the local stop in force.
            // The durable stop may then coincide with a later control or
            // with reconciliation instead of the original request.
            if self.reconciled_at != Some(stop)
                && !events.iter().any(|event| {
                    event.generation == stop
                        && matches!(event.change, Change::Pause | Change::Cancel)
                })
            {
                require(generations.insert(stop))?;
            }
            expected.stop(cause, self.stop_ms, stop);
            last = stop;
        }
        if let Some(done) = self.reconciled_at {
            match self.audit.outcome {
                Outcome::Clean if self.audit.prepared && done > last => {
                    expected.audit.outcome = Outcome::Clean
                }
                Outcome::Stopped(_) if done >= last => {}
                _ => return Err(Error::Invalid),
            }
            if !events
                .iter()
                .any(|e| e.generation == done && e.change == Change::Fail)
            {
                require(generations.insert(done))?;
            }
            expected.reconciled_at = Some(done);
            expected.audit.cleanup = Cleanup::Verified;
        }
        require(self == &expected)
    }
}
