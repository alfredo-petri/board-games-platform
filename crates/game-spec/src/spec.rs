use serde_json::Value;

use crate::Problem;

/// A valid description of a game.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSpec {
    document: Value,
    canonical: String,
}

impl GameSpec {
    /// Reads the text of a description, or tells which fields prevent it.
    pub fn read(_text: &str) -> Result<Self, Vec<Problem>> {
        Err(Vec::new())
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
