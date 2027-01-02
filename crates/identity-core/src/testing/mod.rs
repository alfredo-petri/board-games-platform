//! Test support shared by the crates: rows placed directly in a storage, an adapter in memory and
//! the contract suite.

pub mod contract;
mod memory;

use uuid::Uuid;

pub use self::memory::MemoryVisits;
use crate::{Nickname, Secret, Seed, Visit, visit_token};

/// The instant of the contract fixtures, 2027-01-01T12:00:00.123Z.
pub const NOW_MS: i64 = 1_798_804_800_123;
/// One hour later.
pub const LATER_MS: i64 = NOW_MS + 3_600_000;

/// A valid secret that starts with the letter, from `A` to `Z`.
pub fn secret(letter: char) -> Secret {
    let text = format!("{letter}{}", "A".repeat(42));
    text.parse().expect("a valid secret")
}

pub fn nickname(text: &str) -> Nickname {
    text.parse().expect("a valid nickname")
}

/// The seed drawn by a source whose first draws are numbered from this.
pub fn seed(number: u8) -> Seed {
    let mut bytes = [0; 32];
    bytes[15] = number;
    bytes[31] = number + 1;
    Seed::from_bytes(bytes)
}

/// A row of invites, usable until `LATER_MS` unless changed.
#[derive(Clone, Debug)]
pub struct StoredInvite {
    pub id: Uuid,
    pub secret: Secret,
    pub expires_at_ms: i64,
    pub used: bool,
    pub revoked: bool,
}

impl StoredInvite {
    /// Numbered from 1, with the secret of the letter.
    pub fn new(number: u8, letter: char) -> Self {
        Self {
            id: Uuid::from_u128(0x4000_8000_0000_0000_0000 | u128::from(number)),
            secret: secret(letter),
            expires_at_ms: LATER_MS,
            used: false,
            revoked: false,
        }
    }
}

/// A row of visits, active until `LATER_MS` unless changed.
#[derive(Clone, Debug)]
pub struct StoredVisit {
    pub invite: Uuid,
    pub attempt: Secret,
    pub seed: Seed,
    pub nickname: Nickname,
    pub expires_at_ms: i64,
    pub revoked: bool,
}

impl StoredVisit {
    /// Came from the invite, with the attempt of the letter and the first seed of a source.
    pub fn new(invite: &StoredInvite, letter: char, name: &str) -> Self {
        Self {
            invite: invite.id,
            attempt: secret(letter),
            seed: seed(1),
            nickname: nickname(name),
            expires_at_ms: LATER_MS,
            revoked: false,
        }
    }

    pub fn token(&self) -> Secret {
        visit_token(&self.seed, &self.attempt)
    }

    /// What its visitor sees.
    pub fn visit(&self) -> Visit {
        Visit {
            nickname: self.nickname.clone(),
            expires_at_ms: self.expires_at_ms,
        }
    }
}

/// Access to the rows that does not go through the operations under test.
pub trait Rows: Sync {
    fn put_invite(&self, invite: &StoredInvite) -> impl Future<Output = ()> + Send;

    fn put_visit(&self, visit: &StoredVisit) -> impl Future<Output = ()> + Send;

    /// The ids of the invites, in order.
    fn invites(&self) -> impl Future<Output = Vec<Uuid>> + Send;

    /// The invite and the nickname of each visit, in the order of the invites.
    fn visits(&self) -> impl Future<Output = Vec<(Uuid, String)>> + Send;

    /// Places a used invite and its visit.
    fn put_both(
        &self,
        invite: &StoredInvite,
        visit: &StoredVisit,
    ) -> impl Future<Output = ()> + Send {
        async move {
            let used = StoredInvite {
                used: true,
                ..invite.clone()
            };
            self.put_invite(&used).await;
            self.put_visit(visit).await;
        }
    }
}
