use identity_core::{Action, Person, Refusal, authorize};

#[test]
fn i15_a_visitor_needs_an_account_to_create_a_project() {
    let decision = authorize(Person::Visitor, Action::CreateProject);

    assert_eq!(decision, Err(Refusal::AccountRequired));
}

#[test]
fn i15_a_visitor_cannot_tell_whether_a_project_exists() {
    let decision = authorize(Person::Visitor, Action::EditProject);

    assert_eq!(decision, Err(Refusal::NotFound));
}

#[test]
fn i15_a_visitor_cannot_tell_whether_a_package_exists() {
    let decision = authorize(Person::Visitor, Action::ExaminePackage);

    assert_eq!(decision, Err(Refusal::NotFound));
}
