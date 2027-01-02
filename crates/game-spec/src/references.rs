use serde_json::Value;

use crate::problem::{Code, Problem};
use crate::rules::{evaluated, items, list, operations, text};

/// The section where a name must exist, the name and the path of the field that has it.
type Reference<'a> = (&'static str, &'a str, String);

/// Every name must exist in its section.
pub fn check(spec: &Value) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (section, name, path) in references(spec) {
        if spec[section].get(name).is_none() {
            problems.push(Problem::new(path, Code::UnknownReference));
        }
    }
    problems
}

fn references(spec: &Value) -> Vec<Reference<'_>> {
    let first = text(spec, "firstPhase");
    let ranking = text(&spec["end"]["ranking"], "counter");
    let mut found = vec![
        ("phases", first, "/firstPhase".to_owned()),
        ("counters", ranking, "/end/ranking/counter".to_owned()),
    ];
    for (_, phase, path) in items(&spec["phases"], "/phases") {
        for (action, path) in list(&phase["actions"], &format!("{path}/actions")) {
            found.push(("actions", action.as_str().unwrap_or_default(), path));
        }
        let next = &phase["next"];
        let targets = [
            (next, format!("{path}/next")),
            (&next["repeat"], format!("{path}/next/repeat")),
            (&next["then"], format!("{path}/next/then")),
        ];
        for (target, path) in targets {
            if let Some(name) = target.as_str() {
                found.push(("phases", name, path));
            }
        }
    }
    let mut rules = evaluated(spec);
    for (_, value, path) in items(&spec["computed"], "/computed") {
        rules.push((value, path));
    }
    for (rule, path) in rules {
        for (operation, path) in operations(rule, &path) {
            for (section, field) in named_in(operation) {
                let name = text(operation, field);
                found.push((section, name, format!("{path}/{field}")));
            }
        }
    }
    found
}

/// The section and the field of each name in the operation itself, not in its arguments.
fn named_in(operation: &Value) -> Vec<(&'static str, &'static str)> {
    match text(operation, "op") {
        "parameter" => vec![("parameters", "id")],
        "counter" | "highest" => vec![("counters", "id")],
        "computed" => vec![("computed", "id")],
        "played" => vec![("phases", "id")],
        "roll" => vec![("components", "component"), ("counters", "into")],
        "increase" | "set" => vec![("counters", "counter")],
        _ => Vec::new(),
    }
}
