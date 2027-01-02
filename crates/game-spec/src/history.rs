use std::sync::Arc;

use crate::{GameSpec, Problem};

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
    pub fn propose(&self, text: &str) -> Result<Self, Vec<Problem>> {
        let spec = GameSpec::read(text)?;
        let revision = Revision {
            number: self.revisions.len() + 1,
            text: text.to_owned(),
            canonical: spec.canonical().to_owned(),
        };
        let mut revisions = self.revisions.clone();
        revisions.push(Arc::new(revision));
        Ok(Self { revisions })
    }

    pub fn find(&self, number: usize) -> Option<&Revision> {
        let revision = self.revisions.get(number.checked_sub(1)?)?;
        Some(revision)
    }

    pub fn revisions(&self) -> &[Arc<Revision>] {
        &self.revisions
    }
}
