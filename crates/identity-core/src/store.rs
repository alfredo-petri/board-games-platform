use session_core::StoreError;
use uuid::Uuid;

use crate::{Nickname, SecretDigest, Seed};

/// An invite to the pilot, valid once and only before its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invite {
    /// Names the invite to whoever operates the pilot. It gives no access.
    pub id: Uuid,
    pub digest: SecretDigest,
    /// Milliseconds since the Unix epoch. At this instant it is no longer valid.
    pub expires_at_ms: i64,
}

/// All that a visitor sees about the visit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub nickname: Nickname,
    /// Milliseconds since the Unix epoch. At this instant it has already ended.
    pub expires_at_ms: i64,
}

/// A request to use an invite and start the visit that it allows.
#[derive(Clone, Debug)]
pub struct Entry {
    pub invite: SecretDigest,
    pub attempt: SecretDigest,
    pub seed: Seed,
    pub token: SecretDigest,
    pub visit: Visit,
    /// The session that the browser already has, if any.
    pub current: Option<SecretDigest>,
    pub now_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entered {
    Created(Visit),
    /// The active visit of the same invite and attempt, with the seed of its token.
    Repeated(Visit, Seed),
    /// Unknown, used or revoked.
    InviteInvalid,
    InviteExpired,
    /// The browser has to leave its visit first. The invite stays unused.
    VisitActive,
}

/// What a purge removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Purged {
    pub visits: u64,
    pub invites: u64,
}

/// What the API needs. A visit is active until its end, unless it was revoked.
///
/// Dropping a future interrupts the operation, which then happened as a whole or not at all.
pub trait VisitStore: Send + Sync + 'static {
    /// Uses the invite and stores the visit as a single operation.
    fn enter(&self, entry: Entry) -> impl Future<Output = Result<Entered, StoreError>> + Send;

    fn read(
        &self,
        token: SecretDigest,
        now_ms: i64,
    ) -> impl Future<Output = Result<Option<Visit>, StoreError>> + Send;

    /// Nothing, and no change, without an active visit.
    fn rename(
        &self,
        token: SecretDigest,
        nickname: Nickname,
        now_ms: i64,
    ) -> impl Future<Output = Result<Option<Visit>, StoreError>> + Send;

    /// Removes everything about the active visit. Returns whether there was one.
    fn erase(
        &self,
        token: SecretDigest,
        now_ms: i64,
    ) -> impl Future<Output = Result<bool, StoreError>> + Send;
}

/// What whoever operates the pilot needs. The API never uses it.
pub trait InviteStore: Send + Sync + 'static {
    fn issue(&self, invite: Invite) -> impl Future<Output = Result<(), StoreError>> + Send;

    /// Ends the invite and the visit that came from it, even one confirmed in the meantime.
    /// Returns whether the invite exists.
    fn revoke(&self, id: Uuid) -> impl Future<Output = Result<bool, StoreError>> + Send;

    /// Removes the visits that ended and the invites that neither work nor have a visit.
    fn purge(&self, now_ms: i64) -> impl Future<Output = Result<Purged, StoreError>> + Send;
}
