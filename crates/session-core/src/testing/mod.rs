//! Test support shared by the crates: an adapter in memory, a fixed source and the contract suite.

pub mod contract;
mod memory;

use std::sync::atomic::{AtomicU8, Ordering};

use uuid::Uuid;

pub use self::memory::MemoryStore;
use crate::{PawnColor, Session, Source, State};

/// The instant of the contract fixtures, 2027-01-01T12:00:00.123Z.
pub const FIXTURE_INSTANT_MS: i64 = 1_798_804_800_123;

/// The session of the contract fixtures. Only the id depends on the number, which starts at 1.
pub fn fixture_session(number: u8) -> Session {
    Session {
        id: Uuid::from_u128(0x4000_8000_0000_0000_0000 | u128::from(number)),
        name: "Brisa 42".to_owned(),
        state: State {
            pawn_color: PawnColor::Blue,
            square: 7,
        },
        format_version: 1,
        created_at_ms: FIXTURE_INSTANT_MS,
    }
}

/// Draws `fixture_session(1)`, then the same session with the following ids.
#[derive(Debug, Default)]
pub struct FixtureSource {
    drawn: AtomicU8,
}

impl Source for FixtureSource {
    fn random_bytes(&self) -> [u8; 16] {
        let mut bytes = [0; 16];
        bytes[15] = self.drawn.fetch_add(1, Ordering::Relaxed) + 1;
        bytes
    }

    fn pick(&self, options: u8) -> u8 {
        match options {
            99 => 41,
            20 => 6,
            _ => 0,
        }
    }

    fn now_ms(&self) -> i64 {
        FIXTURE_INSTANT_MS
    }
}
