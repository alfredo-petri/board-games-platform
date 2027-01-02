//! Who is asking and what they may do: access invites, visits without an account, authorization
//! and storage contracts.

mod authorization;
mod nickname;
mod secret;
mod store;
#[cfg(feature = "testing")]
pub mod testing;
mod use_cases;

pub use authorization::{Action, Person, Refusal, authorize};
pub use nickname::{InvalidNickname, Nickname};
pub use secret::{InvalidSecret, Secret, SecretDigest, Seed, visit_token};
pub use store::{Entered, Entry, Invite, InviteStore, Purged, Visit, VisitStore};
pub use use_cases::{
    Entrance, EntryRequest, enter_pilot, erase_visit, issue_invite, read_visit, rename_visitor,
};
