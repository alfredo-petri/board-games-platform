use session_core::{Source, StoreError};
use uuid::Uuid;

use crate::{InviteStore, Nickname, Secret, Visit, VisitStore};

#[derive(Clone, Debug)]
pub struct EntryRequest {
    pub invite: Secret,
    pub attempt: Secret,
    pub nickname: Nickname,
    pub current: Option<Secret>,
}

#[derive(Clone, Debug)]
pub enum Entrance {
    Entered {
        visit: Visit,
        token: Secret,
        /// False for the repetition of an attempt.
        created: bool,
    },
    InviteInvalid,
    InviteExpired,
    VisitActive,
}

/// Starts a visit that lasts this long, or returns the one of the same attempt.
pub async fn enter_pilot(
    _store: &impl VisitStore,
    _source: &impl Source,
    _lifetime_ms: i64,
    _request: EntryRequest,
) -> Result<Entrance, StoreError> {
    Err(StoreError::Internal)
}

/// Nothing if the token does not prove an active visit, whatever the reason.
pub async fn read_visit(
    _store: &impl VisitStore,
    _source: &impl Source,
    _token: &Secret,
) -> Result<Option<Visit>, StoreError> {
    Err(StoreError::Internal)
}

pub async fn rename_visitor(
    _store: &impl VisitStore,
    _source: &impl Source,
    _token: &Secret,
    _nickname: Nickname,
) -> Result<Option<Visit>, StoreError> {
    Err(StoreError::Internal)
}

pub async fn erase_visit(
    _store: &impl VisitStore,
    _source: &impl Source,
    _token: &Secret,
) -> Result<bool, StoreError> {
    Err(StoreError::Internal)
}

/// Returns the id and the secret of a new invite. The secret is not stored anywhere.
pub async fn issue_invite(
    _store: &impl InviteStore,
    _source: &impl Source,
    _lifetime_ms: i64,
) -> Result<(Uuid, Secret), StoreError> {
    Err(StoreError::Internal)
}
