use std::collections::BTreeSet;

use session_core::{PawnColor, Session, Source, State};

/// Picks the same position of every list, wrapping around the short ones.
struct Position {
    index: u8,
    random: u8,
}

impl Source for Position {
    fn random_bytes(&self) -> [u8; 16] {
        [self.random; 16]
    }

    fn pick(&self, options: u8) -> u8 {
        self.index % options
    }

    fn now_ms(&self) -> i64 {
        1_798_804_800_123
    }
}

/// The last position of every list.
struct Last;

impl Source for Last {
    fn random_bytes(&self) -> [u8; 16] {
        [0xff; 16]
    }

    fn pick(&self, options: u8) -> u8 {
        options - 1
    }

    fn now_ms(&self) -> i64 {
        999
    }
}

#[test]
fn s01_the_first_choices_draw_the_lower_limits() {
    let first = Position {
        index: 0,
        random: 0,
    };

    let session = Session::draw(&first);

    let id = session.id.to_string();
    assert_eq!(id, "00000000-0000-4000-8000-000000000000");
    assert_eq!(session.name, "Brisa 1");
    let state = State {
        pawn_color: PawnColor::Blue,
        square: 1,
    };
    assert_eq!(session.state, state);
    assert_eq!(session.format_version, 1);
    assert_eq!(session.created_at_ms, 1_798_804_800_123);
}

#[test]
fn s01_the_last_choices_draw_the_upper_limits() {
    let session = Session::draw(&Last);

    let id = session.id.to_string();
    assert_eq!(id, "ffffffff-ffff-4fff-bfff-ffffffffffff");
    assert_eq!(session.name, "Nuvem 99");
    let state = State {
        pawn_color: PawnColor::Red,
        square: 20,
    };
    assert_eq!(session.state, state);
    assert_eq!(session.format_version, 1);
    assert_eq!(session.created_at_ms, 999);
}

#[test]
fn s01_every_choice_stays_in_the_fixed_lists() {
    let mut words = BTreeSet::new();
    let mut numbers = BTreeSet::new();
    let mut squares = BTreeSet::new();

    for index in 0..=u8::MAX {
        let session = Session::draw(&Position {
            index,
            random: index,
        });
        let (word, number) = session.name.split_once(' ').unwrap_or_default();
        words.insert(word.to_owned());
        numbers.insert(number.to_owned());
        squares.insert(session.state.square);
    }

    assert!(words.iter().eq(["Brisa", "Farol", "Nuvem"]), "{words:?}");
    let every_number: BTreeSet<String> = (1..=99).map(|number: u8| number.to_string()).collect();
    assert_eq!(numbers, every_number);
    let every_square: BTreeSet<u8> = (1..=20).collect();
    assert_eq!(squares, every_square);
}
