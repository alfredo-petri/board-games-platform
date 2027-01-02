use std::fs;
use std::path::Path;

use serde_json::{Value, json};

fn contract(name: &str) -> String {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/game-spec");
    fs::read_to_string(directory.join(name)).expect("read the contract")
}

pub fn dice() -> String {
    contract("dice.json")
}

pub fn dice_canonical() -> String {
    contract("dice.canonical.json").trim_end().to_owned()
}

/// The codes and the cases that both languages share.
pub fn shared() -> Value {
    serde_json::from_str(&contract("cases.json")).expect("the cases are JSON")
}

pub fn list(value: &Value) -> &[Value] {
    value.as_array().expect("the case has a list here")
}

pub fn text(value: &Value) -> &str {
    value.as_str().expect("the case has a text here")
}

fn size(value: &Value) -> usize {
    let size = value.as_u64().expect("the case has a size here");
    usize::try_from(size).expect("the size fits")
}

/// The canonical reading that the case expects, when it has one.
pub fn expected_reading(case: &Value) -> Option<String> {
    match case.get("reading").map(text) {
        Some("dice") => Some(dice_canonical()),
        reading => reading.map(str::to_owned),
    }
}

/// The text of the document that the case describes.
pub fn document(case: &Value) -> String {
    if let Some(changes) = case.get("changes") {
        return changed(list(changes));
    }
    if let Some(replace) = case.get("replace") {
        let (from, to) = (text(&replace[0]), text(&replace[1]));
        assert_eq!(dice().matches(from).count(), 1, "once: {from}");
        return dice().replace(from, to);
    }
    if let Some(bytes) = case.get("padTo") {
        let missing = size(bytes) - dice().len();
        return dice() + &" ".repeat(missing);
    }
    if let Some(levels) = case.get("nest") {
        return "[".repeat(size(levels)) + &"]".repeat(size(levels));
    }
    text(&case["text"]).to_owned()
}

/// The dice example after the changes.
pub fn changed(changes: &[Value]) -> String {
    let mut document: Value = serde_json::from_str(&dice()).expect("the example is JSON");
    for change in changes {
        apply(&mut document, change);
    }
    document.to_string()
}

fn apply(document: &mut Value, change: &Value) {
    if let Some(path) = change.get("set") {
        set(document, text(path), change["value"].clone());
    } else if let Some(path) = change.get("remove") {
        let (parent, key) = split(text(path));
        let fields = at(document, parent).as_object_mut();
        let removed = fields.expect("remove from an object").remove(&key);
        assert!(removed.is_some(), "nothing to remove: {path}");
    } else if let Some(path) = change.get("fill") {
        let target = at(document, text(path));
        fill(target, size(&change["upTo"]), &change["value"]);
    } else {
        let path = text(&change["chain"]);
        let last = size(&change["upTo"]);
        for number in 1..last {
            let next = json!({ "op": "computed", "id": format!("link{}", number + 1) });
            set(document, &format!("{path}/link{number}"), next);
        }
        set(document, &format!("{path}/link{last}"), json!(1));
    }
}

fn set(document: &mut Value, path: &str, value: Value) {
    let (parent, key) = split(path);
    match at(document, parent) {
        Value::Object(fields) => {
            fields.insert(key, value);
        }
        Value::Array(items) => {
            let index: usize = key.parse().expect("the position in a list");
            if index == items.len() {
                items.push(value);
            } else {
                items[index] = value;
            }
        }
        _ => panic!("not a container: {parent}"),
    }
}

fn fill(target: &mut Value, up_to: usize, value: &Value) {
    match target {
        Value::Object(fields) => {
            let mut number = 1;
            while fields.len() < up_to {
                fields.insert(format!("extra{number}"), value.clone());
                number += 1;
            }
        }
        Value::Array(items) => items.resize(up_to, value.clone()),
        _ => panic!("only an object or a list can be filled"),
    }
}

/// The path of the container and the name of the field.
fn split(path: &str) -> (&str, String) {
    let (parent, key) = path.rsplit_once('/').expect("the path of a field");
    (parent, key.replace("~1", "/").replace("~0", "~"))
}

fn at<'a>(document: &'a mut Value, path: &str) -> &'a mut Value {
    document.pointer_mut(path).expect("the path exists")
}
