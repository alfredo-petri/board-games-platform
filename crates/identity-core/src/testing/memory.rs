use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use session_core::StoreError;
use uuid::Uuid;

use crate::testing::{Rows, StoredInvite, StoredVisit};
use crate::{
    Entered, Entry, Invite, InviteStore, Nickname, Purged, SecretDigest, Seed, Visit, VisitStore,
};

/// Keeps invites and visits in the memory of the process.
#[derive(Default)]
pub struct MemoryVisits {
    tables: Mutex<Tables>,
}

#[derive(Default)]
struct Tables {
    invites: BTreeMap<Uuid, InviteRow>,
    /// By the invite they came from.
    visits: BTreeMap<Uuid, VisitRow>,
}

struct InviteRow {
    digest: SecretDigest,
    expires_at_ms: i64,
    used: bool,
    revoked: bool,
}

struct VisitRow {
    attempt: SecretDigest,
    seed: Seed,
    token: SecretDigest,
    visit: Visit,
    revoked: bool,
}

impl VisitRow {
    fn is_active(&self, now_ms: i64) -> bool {
        !self.revoked && self.visit.expires_at_ms > now_ms
    }
}

impl Tables {
    /// The invite of the active visit that the token proves.
    fn active(&self, token: SecretDigest, now_ms: i64) -> Option<Uuid> {
        let mut visits = self.visits.iter();
        let found = visits.find(|(_, row)| row.token == token && row.is_active(now_ms));
        found.map(|(invite, _)| *invite)
    }
}

impl MemoryVisits {
    fn lock(&self) -> Result<MutexGuard<'_, Tables>, StoreError> {
        self.tables.lock().map_err(|_| StoreError::Internal)
    }

    fn rows(&self) -> MutexGuard<'_, Tables> {
        self.tables.lock().expect("the rows are available")
    }
}

impl VisitStore for MemoryVisits {
    async fn enter(&self, entry: Entry) -> Result<Entered, StoreError> {
        let mut tables = self.lock()?;
        let current = entry.current;
        let has_visit = current.is_some_and(|token| tables.active(token, entry.now_ms).is_some());
        let Tables { invites, visits } = &mut *tables;
        let mut candidates = invites.iter_mut();
        let found = candidates.find(|(_, invite)| invite.digest == entry.invite);
        let Some((id, invite)) = found else {
            return Ok(Entered::InviteInvalid);
        };
        if let Some(row) = visits.get(id)
            && row.attempt == entry.attempt
            && row.is_active(entry.now_ms)
        {
            return Ok(Entered::Repeated(row.visit.clone(), row.seed));
        }
        if invite.used || invite.revoked {
            return Ok(Entered::InviteInvalid);
        }
        if invite.expires_at_ms <= entry.now_ms {
            return Ok(Entered::InviteExpired);
        }
        if has_visit {
            return Ok(Entered::VisitActive);
        }
        invite.used = true;
        let row = VisitRow {
            attempt: entry.attempt,
            seed: entry.seed,
            token: entry.token,
            visit: entry.visit.clone(),
            revoked: false,
        };
        visits.insert(*id, row);
        Ok(Entered::Created(entry.visit))
    }

    async fn read(&self, token: SecretDigest, now_ms: i64) -> Result<Option<Visit>, StoreError> {
        let tables = self.lock()?;
        let invite = tables.active(token, now_ms);
        let row = invite.and_then(|invite| tables.visits.get(&invite));
        Ok(row.map(|row| row.visit.clone()))
    }

    async fn rename(
        &self,
        token: SecretDigest,
        nickname: Nickname,
        now_ms: i64,
    ) -> Result<Option<Visit>, StoreError> {
        let mut tables = self.lock()?;
        let invite = tables.active(token, now_ms);
        let row = invite.and_then(|invite| tables.visits.get_mut(&invite));
        Ok(row.map(|row| {
            row.visit.nickname = nickname;
            row.visit.clone()
        }))
    }

    async fn erase(&self, token: SecretDigest, now_ms: i64) -> Result<bool, StoreError> {
        let mut tables = self.lock()?;
        let invite = tables.active(token, now_ms);
        let removed = invite.and_then(|invite| tables.visits.remove(&invite));
        Ok(removed.is_some())
    }
}

impl InviteStore for MemoryVisits {
    async fn issue(&self, invite: Invite) -> Result<(), StoreError> {
        let row = InviteRow {
            digest: invite.digest,
            expires_at_ms: invite.expires_at_ms,
            used: false,
            revoked: false,
        };
        self.lock()?.invites.insert(invite.id, row);
        Ok(())
    }

    async fn revoke(&self, id: Uuid) -> Result<bool, StoreError> {
        let mut tables = self.lock()?;
        let Some(invite) = tables.invites.get_mut(&id) else {
            return Ok(false);
        };
        invite.revoked = true;
        if let Some(visit) = tables.visits.get_mut(&id) {
            visit.revoked = true;
        }
        Ok(true)
    }

    async fn purge(&self, now_ms: i64) -> Result<Purged, StoreError> {
        let mut tables = self.lock()?;
        let Tables { invites, visits } = &mut *tables;
        let before = (visits.len(), invites.len());
        visits.retain(|_, visit| visit.is_active(now_ms));
        invites.retain(|id, invite| {
            let works = !invite.used && !invite.revoked && invite.expires_at_ms > now_ms;
            works || visits.contains_key(id)
        });
        let removed = |before: usize, after: usize| u64::try_from(before - after);
        Ok(Purged {
            visits: removed(before.0, visits.len()).map_err(|_| StoreError::Internal)?,
            invites: removed(before.1, invites.len()).map_err(|_| StoreError::Internal)?,
        })
    }
}

impl Rows for MemoryVisits {
    async fn put_invite(&self, invite: &StoredInvite) {
        let row = InviteRow {
            digest: invite.secret.digest(),
            expires_at_ms: invite.expires_at_ms,
            used: invite.used,
            revoked: invite.revoked,
        };
        self.rows().invites.insert(invite.id, row);
    }

    async fn put_visit(&self, visit: &StoredVisit) {
        let row = VisitRow {
            attempt: visit.attempt.digest(),
            seed: visit.seed,
            token: visit.token().digest(),
            visit: visit.visit(),
            revoked: visit.revoked,
        };
        self.rows().visits.insert(visit.invite, row);
    }

    async fn invites(&self) -> Vec<Uuid> {
        self.rows().invites.keys().copied().collect()
    }

    async fn visits(&self) -> Vec<(Uuid, String)> {
        let rows = self.rows();
        let visits = rows.visits.iter();
        visits
            .map(|(invite, row)| (*invite, row.visit.nickname.as_str().to_owned()))
            .collect()
    }
}
