use serde_json::Value;

use crate::problem::{Problem, in_order};
use crate::{cycles, document, references, shape};

/// A valid description of a game.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSpec {
    document: Value,
    canonical: String,
}

impl GameSpec {
    /// Reads the text of a description, or tells which fields prevent it.
    pub fn read(text: &str) -> Result<Self, Vec<Problem>> {
        let document = document::parse(text).map_err(|problem| vec![problem])?;
        accept(shape::check(&document))?;
        let document = shape::normalized(&document);
        accept(references::check(&document))?;
        let mut problems = cycles::check_phases(&document);
        problems.extend(cycles::check_computed(&cycles::uses(&document)));
        accept(problems)?;
        Ok(Self {
            canonical: String::new(),
            document,
        })
    }

    /// The fields of `contracts/game-spec/v1.schema.json`. Every rule was already checked.
    pub fn document(&self) -> &Value {
        &self.document
    }

    /// The same text for every document with the same content.
    pub fn canonical(&self) -> &str {
        &self.canonical
    }
}

/// A stage with problems stops the next ones.
fn accept(problems: Vec<Problem>) -> Result<(), Vec<Problem>> {
    if problems.is_empty() {
        Ok(())
    } else {
        Err(in_order(problems))
    }
}
