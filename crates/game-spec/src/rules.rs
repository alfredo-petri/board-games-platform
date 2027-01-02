use serde_json::Value;

use crate::problem::pointer;

/// An item that the author named: its name, its value and its path.
pub type Item<'a> = (&'a str, &'a Value, String);

/// A rule and its path.
pub type Located<'a> = (&'a Value, String);

pub fn items<'a>(node: &'a Value, path: &str) -> Vec<Item<'a>> {
    let fields = node.as_object().into_iter().flatten();
    fields
        .map(|(name, item)| (name.as_str(), item, pointer(path, name)))
        .collect()
}

pub fn list<'a>(node: &'a Value, path: &str) -> Vec<Located<'a>> {
    let items = node.as_array().into_iter().flatten().enumerate();
    items
        .map(|(index, item)| (item, format!("{path}/{index}")))
        .collect()
}

/// The text of a field whose shape was already checked.
pub fn text<'a>(node: &'a Value, field: &str) -> &'a str {
    node[field].as_str().unwrap_or_default()
}

/// The operation and every one inside it. A number has none.
pub fn operations<'a>(rule: &'a Value, path: &str) -> Vec<Located<'a>> {
    let mut found = Vec::new();
    collect(rule, path, &mut found);
    found
}

fn collect<'a>(rule: &'a Value, path: &str, found: &mut Vec<Located<'a>>) {
    if !rule.is_object() {
        return;
    }
    found.push((rule, path.to_owned()));
    for (argument, path) in list(&rule["args"], &format!("{path}/args")) {
        collect(argument, &path, found);
    }
    for field in ["by", "to", "when"] {
        collect(&rule[field], &format!("{path}/{field}"), found);
    }
}

/// The rules that a match evaluates. Computed values are evaluated only where one of them is used.
pub fn evaluated(spec: &Value) -> Vec<Located<'_>> {
    let mut rules = Vec::new();
    for (_, action, path) in items(&spec["actions"], "/actions") {
        rules.push((&action["when"], format!("{path}/when")));
        rules.extend(list(&action["effects"], &format!("{path}/effects")));
    }
    for (_, phase, path) in items(&spec["phases"], "/phases") {
        rules.extend(list(&phase["effects"], &format!("{path}/effects")));
    }
    for (_, highlight, path) in items(&spec["end"]["highlights"], "/end/highlights") {
        rules.push((&highlight["when"], format!("{path}/when")));
    }
    rules
}
