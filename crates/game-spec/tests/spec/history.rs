use game_spec::{Code, GameSpec, History, Problem};
use serde_json::{Value, json};

use crate::cases::{changed, dice, dice_canonical};

fn another_rule() -> Value {
    json!({ "set": "/parameters/bonusFace/value", "value": 5 })
}

/// The history after the text, which is the same one if the text is refused.
fn accepted(history: &History, text: &str) -> History {
    history.propose(text).unwrap_or_else(|_| history.clone())
}

fn numbers(history: &History) -> Vec<usize> {
    let revisions = history.revisions().iter();
    revisions.map(|revision| revision.number).collect()
}

fn codes(proposal: Result<History, Vec<Problem>>) -> Result<History, Vec<Code>> {
    proposal.map_err(|problems| problems.iter().map(|problem| problem.code).collect())
}

/// A candidate for each way of being refused.
fn refused() -> [(String, Code); 4] {
    let reference = json!({ "set": "/firstPhase", "value": "missing" });
    let cycle = json!({ "set": "/phases/roll/next", "value": "roll" });
    let version = json!({ "set": "/formatVersion", "value": 2 });
    [
        (changed(&[reference]), Code::UnknownReference),
        (changed(&[cycle]), Code::UnboundedCycle),
        (changed(&[version]), Code::UnsupportedVersion),
        ("{".to_owned(), Code::InvalidJson),
    ]
}

#[test]
fn gs02_a_corrected_document_is_the_next_version() {
    let first = accepted(&History::default(), &dice());
    let mistake = json!({ "set": "/actions/rollDie/effects/1/counter", "value": "totl" });
    let problem = Problem {
        path: "/actions/rollDie/effects/1/counter".to_owned(),
        code: Code::UnknownReference,
        limit: None,
    };

    let wrong = first.propose(&changed(&[another_rule(), mistake]));
    assert_eq!(wrong, Err(vec![problem]));

    let second = accepted(&first, &changed(&[another_rule()]));
    assert_eq!(numbers(&second), [1_usize, 2]);
    let canonical = dice_canonical().replace("\"value\":6", "\"value\":5");
    let revision = second.find(2).expect("the corrected version");
    assert_eq!(revision.canonical, canonical);
}

#[test]
fn gs17_an_invalid_candidate_replaces_nothing() {
    let first = accepted(&History::default(), &dice());

    for (candidate, code) in refused() {
        assert_eq!(codes(first.propose(&candidate)), Err(vec![code]));
    }

    assert_eq!(numbers(&first), [1_usize]);
    let revision = first.find(1).expect("the last valid version");
    assert_eq!(revision.text, dice());
    assert_eq!(revision.canonical, dice_canonical());
}

#[test]
fn gs17_an_invalid_candidate_creates_no_version() {
    let empty = History::default();

    for (candidate, code) in refused() {
        assert_eq!(codes(empty.propose(&candidate)), Err(vec![code]));
    }

    assert!(empty.revisions().is_empty());
}

#[test]
fn gs18_an_old_version_keeps_its_text_and_its_reading() {
    let text = format!("\n{}  ", dice());
    let first = accepted(&History::default(), &text);

    let second = accepted(&first, &changed(&[another_rule()]));

    let revision = second.find(1);
    assert_eq!(revision.map(|old| old.text.as_str()), Some(text.as_str()));
    assert_eq!(revision, first.find(1));
    let canonical = revision.map(|old| old.canonical.clone());
    assert_eq!(canonical, Some(dice_canonical()));
    let again = GameSpec::read(&text).map(|spec| spec.canonical().to_owned());
    assert_eq!(again, Ok(dice_canonical()));
    assert_eq!(numbers(&first), [1_usize]);
}

#[test]
fn gs18_only_the_versions_that_exist_are_found() {
    let history = accepted(&History::default(), &dice());

    let found = [0, 1, 2, usize::MAX].map(|number| history.find(number).is_some());

    assert_eq!(found, [false, true, false, false]);
}
