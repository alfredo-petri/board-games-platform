use identity_core::{
    Entered, Entry, Invite, InviteStore, Nickname, Purged, SecretDigest, Visit, VisitStore,
};
use session_core::StoreError;
use sqlx::types::Uuid;

use crate::PostgresStore;

/// Not implemented yet.
impl VisitStore for PostgresStore {
    async fn enter(&self, _entry: Entry) -> Result<Entered, StoreError> {
        Err(StoreError::Internal)
    }

    async fn read(&self, _token: SecretDigest, _now_ms: i64) -> Result<Option<Visit>, StoreError> {
        Err(StoreError::Internal)
    }

    async fn rename(
        &self,
        _token: SecretDigest,
        _nickname: Nickname,
        _now_ms: i64,
    ) -> Result<Option<Visit>, StoreError> {
        Err(StoreError::Internal)
    }

    async fn erase(&self, _token: SecretDigest, _now_ms: i64) -> Result<bool, StoreError> {
        Err(StoreError::Internal)
    }
}

/// Not implemented yet.
impl InviteStore for PostgresStore {
    async fn issue(&self, _invite: Invite) -> Result<(), StoreError> {
        Err(StoreError::Internal)
    }

    async fn revoke(&self, _id: Uuid) -> Result<bool, StoreError> {
        Err(StoreError::Internal)
    }

    async fn purge(&self, _now_ms: i64) -> Result<Purged, StoreError> {
        Err(StoreError::Internal)
    }
}
