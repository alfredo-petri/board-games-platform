/// Whoever the session of the request proves to be, never what the request claims.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Person {
    /// Someone with an active visit and no account.
    Visitor,
}

/// What needs a permission of the matrix, by its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// M14.
    CreateProject,
    /// M15.
    EditProject,
    /// M19.
    ExaminePackage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    AccountRequired,
    /// The same answer as for something that does not exist.
    NotFound,
}

/// Not implemented yet: allows everything.
pub fn authorize(_person: Person, _action: Action) -> Result<(), Refusal> {
    Ok(())
}
