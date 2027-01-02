use std::sync::Arc;

use crate::Problem;

/// A valid version of a game. Neither the text nor its reading ever changes.
#[derive(Debug, PartialEq, Eq)]
pub struct Revision {
    pub number: usize,
    pub text: String,
    pub canonical: String,
}

/// The revisions of a game, from 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    revisions: Vec<Arc<Revision>>,
}

impl History {
    /// Returns another history with the next revision. This one stays as it was.
    pub fn propose(&self, _text: &str) -> Result<Self, Vec<Problem>> {
        Err(Vec::new())
    }

    pub fn find(&self, _number: usize) -> Option<&Revision> {
        None
    }

    pub fn revisions(&self) -> &[Arc<Revision>] {
        &self.revisions
    }
}
