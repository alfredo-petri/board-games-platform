use crate::{Creation, Reference, Session, SessionStore, Source, StoreError};

/// Creates a session for the reference, or returns the one it already has.
pub async fn create_session(
    store: &impl SessionStore,
    source: &impl Source,
    reference: &Reference,
) -> Result<Creation, StoreError> {
    let session = Session::draw(source);
    store.create(reference.digest(), session).await
}

pub async fn find_session(
    store: &impl SessionStore,
    reference: &Reference,
) -> Result<Option<Session>, StoreError> {
    store.find(reference.digest()).await
}
