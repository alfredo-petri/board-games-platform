//! The declarative description of a game: format 1, its validation and its revisions.

mod history;
mod problem;
mod spec;

pub use history::{History, Revision};
pub use problem::{Code, Problem};
pub use spec::GameSpec;
