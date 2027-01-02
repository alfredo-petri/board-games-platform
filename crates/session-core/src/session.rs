use uuid::{Builder, Uuid};

const NAMES: [&str; 3] = ["Brisa", "Farol", "Nuvem"];
const COLORS: [PawnColor; 3] = [PawnColor::Blue, PawnColor::Green, PawnColor::Red];
/// Names are numbered from 1 to this.
const NUMBERS: u8 = 99;
/// Squares are numbered from 1 to this.
const SQUARES: u8 = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: Uuid,
    pub name: String,
    pub state: State,
    pub format_version: i16,
    /// Milliseconds since the Unix epoch.
    pub created_at_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub pawn_color: PawnColor,
    pub square: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PawnColor {
    Blue,
    Green,
    Red,
}

/// Where the values of a new session come from.
pub trait Source: Send + Sync + 'static {
    fn random_bytes(&self) -> [u8; 16];

    /// An index from zero up to, but not including, `options`.
    fn pick(&self, options: u8) -> u8;

    /// Milliseconds since the Unix epoch.
    fn now_ms(&self) -> i64;
}

impl Session {
    pub fn draw(source: &impl Source) -> Self {
        let random = source.random_bytes();
        let name = choose(source, NAMES);
        let number = source.pick(NUMBERS) + 1;
        Self {
            id: Builder::from_random_bytes(random).into_uuid(),
            name: format!("{name} {number}"),
            state: State {
                pawn_color: choose(source, COLORS),
                square: source.pick(SQUARES) + 1,
            },
            format_version: 1,
            created_at_ms: source.now_ms(),
        }
    }
}

fn choose<T: Copy>(source: &impl Source, list: [T; 3]) -> T {
    list[usize::from(source.pick(3))]
}
