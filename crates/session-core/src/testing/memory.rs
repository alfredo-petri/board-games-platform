use std::collections::HashMap;
use std::fmt;
use std::sync::{Mutex, MutexGuard};

use crate::{Creation, ReferenceDigest, Session, SessionStore, StoreError};

/// Keeps the sessions in the memory of the process.
#[derive(Default)]
pub struct MemoryStore {
    sessions: Mutex<HashMap<ReferenceDigest, Session>>,
}

/// Shows none of the stored sessions, so that no trace of them reaches a log.
impl fmt::Debug for MemoryStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryStore(..)")
    }
}

impl MemoryStore {
    fn lock(&self) -> Result<MutexGuard<'_, HashMap<ReferenceDigest, Session>>, StoreError> {
        self.sessions.lock().map_err(|_| StoreError::Internal)
    }
}

impl SessionStore for MemoryStore {
    async fn create(
        &self,
        digest: ReferenceDigest,
        session: Session,
    ) -> Result<Creation, StoreError> {
        let mut sessions = self.lock()?;
        if let Some(existing) = sessions.get(&digest) {
            return Ok(Creation::Existing(existing.clone()));
        }
        // The id is unique too. A collision stores nothing and confirms nothing.
        if sessions.values().any(|other| other.id == session.id) {
            return Err(StoreError::Unconfirmed);
        }
        sessions.insert(digest, session.clone());
        Ok(Creation::Created(session))
    }

    async fn find(&self, digest: ReferenceDigest) -> Result<Option<Session>, StoreError> {
        Ok(self.lock()?.get(&digest).cloned())
    }

    async fn ready(&self) -> Result<(), StoreError> {
        Ok(())
    }
}
