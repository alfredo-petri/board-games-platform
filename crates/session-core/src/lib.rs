//! The synthetic example session: domain, use cases and storage contract.

mod reference;
mod session;
mod store;
#[cfg(feature = "testing")]
pub mod testing;
mod use_cases;

pub use reference::{InvalidReference, Reference, ReferenceDigest};
pub use session::{PawnColor, Session, Source, State};
pub use store::{Cause, Creation, SessionStore, StoreError};
pub use use_cases::{create_session, find_session};
