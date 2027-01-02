//! The initial limits of format 1, from `specs/007-gamespec.md`.

/// The smallest and the largest value.
pub type Range = (i64, i64);

pub const BYTES: usize = 65_536;
pub const DEPTH: usize = 16;
pub const PROBLEMS: usize = 50;
pub const NUMBER: Range = (-1_000_000, 1_000_000);
pub const SEATS: Range = (2, 6);
pub const SIDES: Range = (2, 100);
pub const PIECES: i64 = 300;
pub const REPEATS: i64 = 100;
/// Code points.
pub const TITLE: usize = 80;
/// The arguments of the operations that take several.
pub const TERMS: (usize, usize) = (2, 8);
pub const PHASES: usize = 32;
pub const ACTIONS: usize = 64;
pub const EFFECTS: usize = 32;
pub const OPERATIONS: usize = 2_000;
