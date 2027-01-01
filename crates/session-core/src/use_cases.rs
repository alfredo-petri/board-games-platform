use crate::{Creation, Reference, Session, SessionStore, Source, StoreError};

/// Creates a session for the reference, or returns the one it already has.
pub async fn create_session(
    _store: &impl SessionStore,
    _source: &impl Source,
    _reference: &Reference,
) -> Result<Creation, StoreError> {
    Err(StoreError::Internal)
}

pub async fn find_session(
    _store: &impl SessionStore,
    _reference: &Reference,
) -> Result<Option<Session>, StoreError> {
    Ok(None)
}
