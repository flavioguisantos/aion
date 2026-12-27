//! The only launch path is reserved -> prepared -> armed -> released.
//! Guard facts are injected, never inferred from time or a process ID.

use super::*;

impl Supervisor {
    fn owner(&self, ticket: Ticket, phase: Phase, identity: Option<Identity>) -> Result<usize> {
        self.check()?;
        let i = self.store.index(ticket)?;
        let launcher = self.launcher.ok_or(Error::Stale)?;
        let workflow = &self.store.workflows[i];
        let attempt = workflow.attempts.last().ok_or(Error::Stale)?;
        if launcher.ticket != ticket
            || launcher.phase != phase
            || launcher.identity != identity
            || self.clock.is_none()
            || attempt.spent.session != self.store.session
            || attempt.identity != identity
            || workflow.slot != ticket.run
            || workflow.snapshot.workflow != WorkflowStatus::Active
        {
            return Err(Error::Stale);
        }
        Ok(i)
    }

    pub(super) fn prepare(&mut self, ticket: Ticket, write: Write) -> Result<Identity> {
        let i = self.owner(ticket, Phase::Reserved, None)?;
        let mut next = self.store.next()?;
        let run = ticket.run.unwrap();
        let identity = Identity {
            owner: next.session,
            run,
            guard: next.allocated(),
            tree: run,
        };
        let attempt = next.workflows[i].attempts.last_mut().unwrap();
        attempt.identity = Some(identity);
        attempt.audit.prepared = true;
        self.commit(next, write)?;
        self.launcher = Some(Launcher {
            ticket,
            phase: Phase::Prepared,
            identity: Some(identity),
        });
        Ok(identity)
    }

    pub(super) fn arm(&mut self, ticket: Ticket, identity: Identity) -> Result<()> {
        self.owner(ticket, Phase::Prepared, Some(identity))?;
        self.launcher.as_mut().unwrap().phase = Phase::Armed;
        Ok(())
    }

    // The host fact includes verified confinement of this tree and verification
    // of the exact program and input represented by the observed request.
    pub(super) fn release(
        &mut self,
        ticket: Ticket,
        identity: Identity,
        observed: &Approval,
        host: &Host<'_>,
        now: u64,
        write: Write,
    ) -> Result<()> {
        let i = self.owner(ticket, Phase::Armed, Some(identity))?;
        self.sample(now)?;
        let attempt = self.store.workflows[i].attempts.last().unwrap();
        let consent = attempt.spent;
        if now >= attempt.deadline_ms {
            return self.reject(i, Cause::Deadline, write);
        }
        if !(consent.issued_ms..consent.expires_ms).contains(&now)
            || *observed != consent.approved
            || !host.verified()
        {
            return self.reject(i, Cause::Recheck, write);
        }
        self.launcher.as_mut().unwrap().phase = Phase::Released;
        Ok(())
    }

    fn reject(&mut self, i: usize, cause: Cause, write: Write) -> Result<()> {
        self.revoke(cause);
        let mut next = self.store.next()?;
        next.workflows[i]
            .attempts
            .last_mut()
            .unwrap()
            .stop(cause, self.clock, next.generation);
        self.commit(next, write)?;
        Err(Error::Stopped)
    }

    // None denotes a guard-confirmed breach-free successful result. A clean
    // result still needs proof of full teardown and a timely owner callback.
    pub(super) fn finish(
        &mut self,
        ticket: Ticket,
        identity: Identity,
        failure: Option<Cause>,
        guard: Guard,
        now: u64,
        write: Write,
    ) -> Result<()> {
        let i = self.owner(ticket, Phase::Released, Some(identity))?;
        if matches!(guard, Guard::RootExited(proof) | Guard::TreeAndResourcesEmpty(proof) if proof != identity)
        {
            return Err(Error::Stale);
        }
        self.sample(now)?;
        let attempt = self.store.workflows[i].attempts.last().unwrap();
        if now >= attempt.deadline_ms {
            return self.reject(i, Cause::Deadline, write);
        }
        if let Some(cause) = failure {
            if !matches!(cause, Cause::Breach | Cause::Failure) {
                return Err(Error::Invalid);
            }
            return self.reject(i, cause, write);
        }
        if !matches!(guard, Guard::TreeAndResourcesEmpty(proof) if proof == identity) {
            return self.reject(i, Cause::Uncertain, write);
        }
        let mut next = self.store.next()?;
        let workflow = &mut next.workflows[i];
        let attempt = workflow.attempts.last_mut().unwrap();
        attempt.audit.outcome = Outcome::Clean;
        attempt.audit.cleanup = Cleanup::Verified;
        attempt.reconciled_at = Some(next.generation);
        workflow.slot = None;
        next.slot = None;
        self.commit(next, write)
    }

    pub(super) fn control(
        &mut self,
        ticket: Ticket,
        change: Change,
        now: u64,
        write: Write,
    ) -> Result<()> {
        self.unlocked()?;
        let i = self.store.index(ticket)?;
        let current = &self.store.workflows[i];
        let last = current.attempts.last();
        let interrupted = current.snapshot.role == RoleStatus::Running
            && last.is_some_and(|a| matches!(a.audit.outcome, Outcome::Stopped(_)));
        let mut next = self.store.next()?;
        if current.grant.is_some() {
            next.retire(1)?;
        }
        let workflow = &mut next.workflows[i];
        workflow.append(next.generation, change)?;
        match change {
            Change::Pause | Change::Cancel if workflow.slot.is_some() => {
                if self.launcher.is_some() {
                    self.sample(now)?;
                }
                let cause = if change == Change::Pause {
                    Cause::Pause
                } else {
                    Cause::Cancel
                };
                self.revoke(cause);
                let (cause, time) = self.revoked.unwrap_or((Cause::OwnerLoss, None));
                workflow
                    .attempts
                    .last_mut()
                    .unwrap()
                    .stop(cause, time, next.generation);
            }
            Change::Pause | Change::Cancel => {}
            Change::Resume | Change::Review(_) => {
                if matches!(self.slot(self.store.slot), Slot::CleanupPending)
                    || workflow.slot.is_some()
                {
                    return Err(Error::Quarantined);
                }
                if change == Change::Resume {
                    if interrupted {
                        workflow.append(next.generation, Change::Fail)?;
                    }
                } else if !last.is_some_and(|a| a.audit.outcome == Outcome::Clean) {
                    return Err(Error::Invalid);
                }
            }
            Change::Start(_) | Change::Fail => return Err(Error::Invalid),
        }
        self.commit(next, write)
    }

    pub(super) fn reconcile(&mut self, ticket: Ticket, guard: Guard, write: Write) -> Result<()> {
        self.unlocked()?;
        let i = self.store.index(ticket)?;
        let current = &self.store.workflows[i];
        if !matches!(self.slot(current.slot), Slot::CleanupPending) {
            return Err(Error::Stale);
        }
        let mut next = self.store.next()?;
        let workflow = &mut next.workflows[i];
        let attempt = workflow.attempts.last_mut().unwrap();
        // Only an unprepared reservation proves absence without a guard.
        if let Some(identity) = attempt.identity
            && !matches!(guard, Guard::TreeAndResourcesEmpty(proof) if proof == identity)
        {
            return Err(Error::Quarantined);
        }
        let (cause, time) = self.revoked.unwrap_or((Cause::OwnerLoss, None));
        attempt.stop(cause, time, next.generation);
        attempt.audit.cleanup = Cleanup::Verified;
        attempt.reconciled_at = Some(next.generation);
        workflow.slot = None;
        next.slot = None;
        if workflow.snapshot.workflow == WorkflowStatus::Active {
            workflow.append(next.generation, Change::Fail)?;
        }
        self.commit(next, write)
    }
}
