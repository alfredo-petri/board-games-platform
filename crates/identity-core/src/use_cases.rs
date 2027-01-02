use session_core::{Source, StoreError};
use uuid::{Builder, Uuid};

use crate::{
    Entered, Entry, Invite, InviteStore, Nickname, Secret, Seed, Visit, VisitStore, visit_token,
};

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
    store: &impl VisitStore,
    source: &impl Source,
    lifetime_ms: i64,
    request: EntryRequest,
) -> Result<Entrance, StoreError> {
    let now_ms = source.now_ms();
    let seed = Seed::draw(source);
    let token = visit_token(&seed, &request.attempt);
    let entry = Entry {
        invite: request.invite.digest(),
        attempt: request.attempt.digest(),
        seed,
        token: token.digest(),
        visit: Visit {
            nickname: request.nickname,
            expires_at_ms: now_ms.saturating_add(lifetime_ms),
        },
        current: request.current.as_ref().map(Secret::digest),
        now_ms,
    };
    Ok(match store.enter(entry).await? {
        Entered::Created(visit) => Entrance::Entered {
            visit,
            token,
            created: true,
        },
        Entered::Repeated(visit, seed) => Entrance::Entered {
            visit,
            token: visit_token(&seed, &request.attempt),
            created: false,
        },
        Entered::InviteInvalid => Entrance::InviteInvalid,
        Entered::InviteExpired => Entrance::InviteExpired,
        Entered::VisitActive => Entrance::VisitActive,
    })
}

/// Nothing if the token does not prove an active visit, whatever the reason.
pub async fn read_visit(
    store: &impl VisitStore,
    source: &impl Source,
    token: &Secret,
) -> Result<Option<Visit>, StoreError> {
    store.read(token.digest(), source.now_ms()).await
}

pub async fn rename_visitor(
    store: &impl VisitStore,
    source: &impl Source,
    token: &Secret,
    nickname: Nickname,
) -> Result<Option<Visit>, StoreError> {
    let now_ms = source.now_ms();
    store.rename(token.digest(), nickname, now_ms).await
}

pub async fn erase_visit(
    store: &impl VisitStore,
    source: &impl Source,
    token: &Secret,
) -> Result<bool, StoreError> {
    store.erase(token.digest(), source.now_ms()).await
}

/// Returns the id and the secret of a new invite. The secret is not stored anywhere.
pub async fn issue_invite(
    store: &impl InviteStore,
    source: &impl Source,
    lifetime_ms: i64,
) -> Result<(Uuid, Secret), StoreError> {
    let id = Builder::from_random_bytes(source.random_bytes()).into_uuid();
    let secret = Secret::draw(source);
    let invite = Invite {
        id,
        digest: secret.digest(),
        expires_at_ms: source.now_ms().saturating_add(lifetime_ms),
    };
    store.issue(invite).await?;
    Ok((id, secret))
}
