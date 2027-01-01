use crate::{Creation, ReferenceDigest, Session, SessionStore, StoreError};

/// Keeps the sessions in the memory of the process.
#[derive(Debug, Default)]
pub struct MemoryStore {}

impl SessionStore for MemoryStore {
    async fn create(
        &self,
        _digest: ReferenceDigest,
        _session: Session,
    ) -> Result<Creation, StoreError> {
        Err(StoreError::Internal)
    }

    async fn find(&self, _digest: ReferenceDigest) -> Result<Option<Session>, StoreError> {
        Ok(None)
    }

    async fn ready(&self) -> Result<(), StoreError> {
        Err(StoreError::Internal)
    }
}
