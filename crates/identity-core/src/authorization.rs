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

/// Decides without any default: a new person or action does not compile before it has a decision.
pub fn authorize(person: Person, action: Action) -> Result<(), Refusal> {
    match (person, action) {
        (Person::Visitor, Action::CreateProject) => Err(Refusal::AccountRequired),
        (Person::Visitor, Action::EditProject) => Err(Refusal::NotFound),
        (Person::Visitor, Action::ExaminePackage) => Err(Refusal::NotFound),
    }
}
