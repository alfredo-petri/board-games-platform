use game_spec::{Code, GameSpec, Problem};
use serde_json::{Value, json};

use crate::cases::{self, list, text};

/// Every case of the scenario gives the problems and the reading of the contract.
fn check(scenario: &str) {
    let shared = cases::shared();
    let cases: Vec<&Value> = list(&shared["cases"])
        .iter()
        .filter(|case| case["scenario"] == scenario)
        .collect();
    assert!(!cases.is_empty(), "{scenario} has no case");

    let failures: Vec<String> = cases.into_iter().filter_map(failure).collect();

    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn failure(case: &Value) -> Option<String> {
    let name = text(&case["name"]);
    let expected = list(&case["errors"]);
    match GameSpec::read(&cases::document(case)) {
        Ok(_) if !expected.is_empty() => Some(format!("{name}: accepted")),
        Ok(spec) => {
            let reading = cases::expected_reading(case)?;
            let differs = spec.canonical() != reading;
            differs.then(|| format!("{name}: read as {}", spec.canonical()))
        }
        Err(problems) => {
            let found: Vec<Value> = problems.iter().map(to_json).collect();
            let differs = expected.is_empty() || found != expected;
            differs.then(|| format!("{name}: refused with {}", Value::from(found)))
        }
    }
}

fn to_json(problem: &Problem) -> Value {
    let mut fields = json!({ "path": problem.path, "code": problem.code.as_str() });
    if let Some(limit) = problem.limit {
        fields["limit"] = limit.into();
    }
    fields
}

#[test]
fn gs01_a_valid_document_has_one_canonical_reading() {
    check("GS01");
}

#[test]
fn gs03_a_name_must_exist_in_the_right_section() {
    check("GS03");
}

#[test]
fn gs04_no_cycle_goes_on_without_a_limit() {
    check("GS04");
}

#[test]
fn gs05_only_format_1_is_read() {
    check("GS05");
}

#[test]
fn gs06_code_is_never_a_rule() {
    check("GS06");
}

#[test]
fn gs07_only_resources_of_the_catalog_are_accepted() {
    check("GS07");
}

#[test]
fn gs08_each_field_has_one_shape() {
    check("GS08");
}

#[test]
fn gs09_each_number_has_its_range() {
    check("GS09");
}

#[test]
fn gs10_the_document_has_a_size_and_a_depth() {
    check("GS10");
}

#[test]
fn gs11_the_collections_have_limits() {
    check("GS11");
}

#[test]
fn gs12_the_operations_are_counted_at_each_use() {
    check("GS12");
}

#[test]
fn gs13_the_errors_have_an_order_and_a_limit() {
    check("GS13");
}

#[test]
fn gs14_numbers_are_read_as_in_a_browser() {
    check("GS14");
}

#[test]
fn gs15_text_is_read_as_in_a_browser() {
    check("GS15");
}

#[test]
fn gs16_a_stage_with_errors_stops_the_next_ones() {
    check("GS16");
}

#[test]
fn gs20_the_codes_are_those_of_the_contract() {
    let shared = cases::shared();
    let expected: Vec<&str> = list(&shared["codes"]).iter().map(text).collect();

    assert_eq!(Code::ALL.map(Code::as_str).to_vec(), expected);
}

#[test]
fn gs20_the_canonical_text_is_read_as_itself() {
    let text = cases::dice_canonical();

    let reading = GameSpec::read(&text).map(|spec| spec.canonical().to_owned());

    assert_eq!(reading, Ok(text));
}
