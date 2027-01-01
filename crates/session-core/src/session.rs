use uuid::Uuid;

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
    pub fn draw(_source: &impl Source) -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            state: State {
                pawn_color: PawnColor::Green,
                square: 0,
            },
            format_version: 0,
            created_at_ms: 0,
        }
    }
}
