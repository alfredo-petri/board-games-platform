use crate::{ReferenceDigest, Session};

/// The stored session and whether this call created it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Creation {
    Created(Session),
    Existing(Session),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// The write may or may not have been stored.
    Unconfirmed,
    Unavailable(Cause),
    Internal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Connection,
    /// The statement reached its own time limit.
    Statement,
    /// The schema is not exactly the one this version expects.
    Migration,
}

/// Dropping a future interrupts the operation. It must not leave a half-used resource behind.
pub trait SessionStore: Send + Sync + 'static {
    /// Stores the session unless the digest already has one, which is never changed.
    fn create(
        &self,
        digest: ReferenceDigest,
        session: Session,
    ) -> impl Future<Output = Result<Creation, StoreError>> + Send;

    fn find(
        &self,
        digest: ReferenceDigest,
    ) -> impl Future<Output = Result<Option<Session>, StoreError>> + Send;

    /// Succeeds only when the other operations can be served.
    fn ready(&self) -> impl Future<Output = Result<(), StoreError>> + Send;
}
