//! The declarative description of a game: format 1, its validation and its revisions.

mod canonical;
mod cycles;
mod document;
mod history;
mod limits;
mod problem;
mod references;
mod rules;
mod shape;
mod spec;
mod totals;

pub use history::{History, Revision};
pub use problem::{Code, Problem};
pub use spec::GameSpec;
