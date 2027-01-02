use std::collections::HashSet;

use serde_json::Value;

use crate::limits::{self, Range};
use crate::problem::{Code, Problem, pointer};

const VALUES: [&str; 8] = [
    "parameter",
    "counter",
    "computed",
    "played",
    "highest",
    "add",
    "subtract",
    "multiply",
];
const CONDITIONS: [&str; 5] = ["equal", "less", "all", "any", "not"];
const EFFECTS: [&str; 3] = ["roll", "increase", "set"];
/// Reserved until the proof of a challenge is decided.
const UNAVAILABLE: &str = "verdict";

/// Checks the version and then the fields, types, options, names and ranges.
pub fn check(document: &Value) -> Vec<Problem> {
    let mut shape = Shape::default();
    if !document.is_object() {
        shape.report("", Code::ExpectedObject);
    } else if shape.is_supported(document) {
        shape.game_spec(document);
    }
    shape.problems
}

/// The same value with each number as an integer, such as 6 for 6.0.
pub fn normalized(node: &Value) -> Value {
    match node {
        Value::Number(_) => integer_of(node).map_or(Value::Null, Value::from),
        Value::Array(items) => items.iter().map(normalized).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| (name.clone(), normalized(value)))
            .collect(),
        _ => node.clone(),
    }
}

/// The integer that a number stands for. One that does not fit becomes the closest that does.
fn integer_of(node: &Value) -> Option<i64> {
    let number = node.as_f64()?;
    (number.fract() == 0.0).then_some(number as i64)
}

fn is_id(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() <= 40
        && bytes.first().is_some_and(u8::is_ascii_lowercase)
        && bytes.iter().all(u8::is_ascii_alphanumeric)
}

fn is_title(text: &str) -> bool {
    (1..=limits::TITLE).contains(&text.chars().count())
        && !text.contains(char::is_control)
        && !text.starts_with(' ')
        && !text.ends_with(' ')
}

/// A known field that is present: its name, its value and its path.
type Field<'a> = (&'a str, &'a Value, String);

/// Checks one node and everything inside it.
type Check = fn(&mut Shape, &Value, &str);

#[derive(Default)]
struct Shape {
    problems: Vec<Problem>,
}

impl Shape {
    fn report(&mut self, path: &str, code: Code) {
        self.problems.push(Problem::new(path, code));
    }

    /// In another format, no other field can be judged.
    fn is_supported(&mut self, document: &Value) -> bool {
        let path = "/formatVersion";
        let Some(version) = document.get("formatVersion") else {
            self.report(path, Code::MissingField);
            return false;
        };
        match integer_of(version) {
            Some(1) => return true,
            Some(_) => {
                let problem = Problem::with_limit(path, Code::UnsupportedVersion, 1);
                self.problems.push(problem);
            }
            None => self.report(path, Code::ExpectedInteger),
        }
        false
    }

    fn game_spec(&mut self, document: &Value) {
        let required = [
            "formatVersion",
            "name",
            "seats",
            "parameters",
            "components",
            "counters",
            "computed",
            "actions",
            "phases",
            "firstPhase",
            "end",
        ];
        for (name, node, path) in self.fields(document, "", &required, &[]) {
            match name {
                "name" => self.title(node, &path),
                "seats" => self.seats(node, &path),
                "parameters" => self.items(node, &path, Self::parameter),
                "components" => self.items(node, &path, Self::component),
                "counters" => self.items(node, &path, Self::counter),
                "computed" => self.items(node, &path, Self::value),
                "actions" => self.items(node, &path, Self::action),
                "phases" => self.items(node, &path, Self::phase),
                "firstPhase" => self.id(node, &path),
                "end" => self.end(node, &path),
                _ => {}
            }
        }
    }

    fn seats(&mut self, node: &Value, path: &str) {
        for (_, bound, path) in self.fields(node, path, &["min", "max"], &[]) {
            self.integer(bound, &path, limits::SEATS);
        }
        self.bounds(node, path, limits::SEATS);
    }

    fn parameter(&mut self, node: &Value, path: &str) {
        let required = ["value", "min", "max", "variable"];
        for (name, node, path) in self.fields(node, path, &required, &[]) {
            match name {
                "variable" => self.boolean(node, &path),
                _ => self.number(node, &path),
            }
        }
        let Some(range) = self.bounds(node, path, limits::NUMBER) else {
            return;
        };
        if within(node, "value", limits::NUMBER).is_some() {
            self.integer(&node["value"], &pointer(path, "value"), range);
        }
    }

    /// The range that the author wrote, when it makes sense.
    fn bounds(&mut self, node: &Value, path: &str, limits: Range) -> Option<Range> {
        let min = within(node, "min", limits)?;
        let max = within(node, "max", limits)?;
        if max < min {
            let path = pointer(path, "max");
            let problem = Problem::with_limit(path, Code::BelowMinimum, min);
            self.problems.push(problem);
            return None;
        }
        Some((min, max))
    }

    fn component(&mut self, node: &Value, path: &str) {
        let Some(kind) = self.variant(node, path, "kind", Code::ExpectedObject) else {
            return;
        };
        if kind != "die" {
            self.report(&pointer(path, "kind"), Code::UnknownOption);
            return;
        }
        let required = ["kind", "sides", "count", "resource"];
        for (name, node, path) in self.fields(node, path, &required, &[]) {
            match name {
                "sides" => self.integer(node, &path, limits::SIDES),
                "count" => self.integer(node, &path, (1, limits::PIECES)),
                "resource" => {
                    self.option(node, &path, &["die-plain"], Code::UnauthorizedResource);
                }
                _ => {}
            }
        }
    }

    fn counter(&mut self, node: &Value, path: &str) {
        let required = ["owner", "visibility", "initial"];
        for (name, node, path) in self.fields(node, path, &required, &[]) {
            match name {
                "owner" => self.option(node, &path, &["seat"], Code::UnknownOption),
                "visibility" => self.option(node, &path, &["public"], Code::UnknownOption),
                _ => self.number(node, &path),
            }
        }
    }

    fn action(&mut self, node: &Value, path: &str) {
        for (name, node, path) in self.fields(node, path, &["effects"], &["when"]) {
            match name {
                "when" => self.condition(node, &path),
                _ => self.list(node, &path, (1, usize::MAX), Self::effect),
            }
        }
    }

    fn phase(&mut self, node: &Value, path: &str) {
        let Some(mode) = self.variant(node, path, "mode", Code::ExpectedObject) else {
            return;
        };
        let required = match mode {
            "turns" => ["mode", "actions", "next"],
            "automatic" => ["mode", "effects", "next"],
            _ => {
                self.report(&pointer(path, "mode"), Code::UnknownOption);
                return;
            }
        };
        for (name, node, path) in self.fields(node, path, &required, &[]) {
            match name {
                "actions" => self.phase_actions(node, &path),
                "effects" => self.list(node, &path, (1, usize::MAX), Self::effect),
                "next" => self.next(node, &path),
                _ => {}
            }
        }
    }

    fn phase_actions(&mut self, node: &Value, path: &str) {
        self.list(node, path, (1, usize::MAX), Self::id);
        let mut seen = HashSet::new();
        for (index, name) in node.as_array().into_iter().flatten().enumerate() {
            let Some(name) = name.as_str().filter(|name| is_id(name)) else {
                continue;
            };
            if !seen.insert(name) {
                self.report(&format!("{path}/{index}"), Code::DuplicateItem);
            }
        }
    }

    fn next(&mut self, node: &Value, path: &str) {
        if !node.is_object() {
            self.target(node, path);
            return;
        }
        for (name, node, path) in self.fields(node, path, &["repeat", "max", "then"], &[]) {
            match name {
                "repeat" => self.id(node, &path),
                "max" => self.integer(node, &path, (1, limits::REPEATS)),
                _ => self.target(node, &path),
            }
        }
    }

    /// A phase, or null for the end of the match.
    fn target(&mut self, node: &Value, path: &str) {
        match node {
            Value::Null => {}
            Value::String(_) => self.id(node, path),
            _ => self.report(path, Code::ExpectedNext),
        }
    }

    fn end(&mut self, node: &Value, path: &str) {
        for (name, node, path) in self.fields(node, path, &["ranking", "highlights"], &[]) {
            match name {
                "ranking" => self.ranking(node, &path),
                _ => self.items(node, &path, Self::highlight),
            }
        }
    }

    fn ranking(&mut self, node: &Value, path: &str) {
        for (name, node, path) in self.fields(node, path, &["counter", "order", "tie"], &[]) {
            match name {
                "counter" => self.id(node, &path),
                "order" => {
                    self.option(node, &path, &["highest", "lowest"], Code::UnknownOption);
                }
                _ => self.option(node, &path, &["shared"], Code::UnknownOption),
            }
        }
    }

    fn highlight(&mut self, node: &Value, path: &str) {
        for (_, node, path) in self.fields(node, path, &["when"], &[]) {
            self.condition(node, &path);
        }
    }

    fn value(&mut self, node: &Value, path: &str) {
        if node.is_number() {
            self.number(node, path);
            return;
        }
        let Some(op) = self.variant(node, path, "op", Code::ExpectedValue) else {
            return;
        };
        match op {
            "parameter" | "counter" | "computed" | "played" => {
                self.operation(node, path, &["op", "id"]);
            }
            "highest" => self.operation(node, path, &["op", "id", "among"]),
            "add" => self.arguments(node, path, limits::TERMS, Self::value),
            "subtract" | "multiply" => self.arguments(node, path, (2, 2), Self::value),
            _ => self.unknown_operation(op, path),
        }
    }

    fn condition(&mut self, node: &Value, path: &str) {
        let Some(op) = self.variant(node, path, "op", Code::ExpectedCondition) else {
            return;
        };
        match op {
            "equal" | "less" => self.arguments(node, path, (2, 2), Self::value),
            "all" | "any" => self.arguments(node, path, limits::TERMS, Self::condition),
            "not" => self.arguments(node, path, (1, 1), Self::condition),
            _ => self.unknown_operation(op, path),
        }
    }

    fn effect(&mut self, node: &Value, path: &str) {
        let Some(op) = self.variant(node, path, "op", Code::ExpectedObject) else {
            return;
        };
        match op {
            "roll" => self.operation(node, path, &["op", "component", "into"]),
            "increase" => self.operation(node, path, &["op", "counter", "by"]),
            "set" => self.operation(node, path, &["op", "counter", "to"]),
            _ => self.unknown_operation(op, path),
        }
    }

    /// The fields of an operation without arguments. Only an effect may have a condition.
    fn operation(&mut self, node: &Value, path: &str, required: &[&str]) {
        let is_value = required.contains(&"id");
        let optional: &[&str] = if is_value { &[] } else { &["when"] };
        for (name, node, path) in self.fields(node, path, required, optional) {
            match name {
                "op" => {}
                "among" => self.option(node, &path, &["all", "others"], Code::UnknownOption),
                "by" | "to" => self.value(node, &path),
                "when" => self.condition(node, &path),
                _ => self.id(node, &path),
            }
        }
    }

    fn arguments(&mut self, node: &Value, path: &str, size: (usize, usize), check: Check) {
        for (name, node, path) in self.fields(node, path, &["op", "args"], &[]) {
            if name == "args" {
                self.list(node, &path, size, check);
            }
        }
    }

    fn unknown_operation(&mut self, op: &str, path: &str) {
        let mut places = [&VALUES[..], &CONDITIONS[..], &EFFECTS[..]].into_iter();
        let code = if op == UNAVAILABLE {
            Code::UnavailableOperation
        } else if places.any(|operations| operations.contains(&op)) {
            Code::MisplacedOperation
        } else {
            Code::UnknownOperation
        };
        self.report(&pointer(path, "op"), code);
    }

    /// The field that decides the others. Without it, they cannot be judged.
    fn variant<'a>(
        &mut self,
        node: &'a Value,
        path: &str,
        field: &str,
        expected: Code,
    ) -> Option<&'a str> {
        let Some(fields) = node.as_object() else {
            self.report(path, expected);
            return None;
        };
        let Some(name) = fields.get(field) else {
            self.report(&pointer(path, field), Code::MissingField);
            return None;
        };
        if !name.is_string() {
            self.report(&pointer(path, field), Code::ExpectedText);
        }
        name.as_str()
    }

    /// Reports the fields that are missing or unknown and returns the others.
    fn fields<'a>(
        &mut self,
        node: &'a Value,
        path: &str,
        required: &[&str],
        optional: &[&str],
    ) -> Vec<Field<'a>> {
        let Some(fields) = node.as_object() else {
            self.report(path, Code::ExpectedObject);
            return Vec::new();
        };
        for name in required {
            if !fields.contains_key(*name) {
                self.report(&pointer(path, name), Code::MissingField);
            }
        }
        let mut known = Vec::new();
        for (name, value) in fields {
            let path = pointer(path, name);
            if required.contains(&name.as_str()) || optional.contains(&name.as_str()) {
                known.push((name.as_str(), value, path));
            } else {
                self.report(&path, Code::UnknownField);
            }
        }
        known
    }

    /// Items that the author named.
    fn items(&mut self, node: &Value, path: &str, check: Check) {
        let Some(items) = node.as_object() else {
            self.report(path, Code::ExpectedObject);
            return;
        };
        for (name, item) in items {
            let path = pointer(path, name);
            if !is_id(name) {
                self.report(&path, Code::InvalidId);
            }
            check(self, item, &path);
        }
    }

    fn list(&mut self, node: &Value, path: &str, size: (usize, usize), check: Check) {
        let Some(items) = node.as_array() else {
            self.report(path, Code::ExpectedList);
            return;
        };
        let (min, max) = size;
        if items.len() < min {
            let problem = Problem::with_count(path, Code::TooFewItems, min);
            self.problems.push(problem);
        }
        if items.len() > max {
            let problem = Problem::with_count(path, Code::TooManyItems, max);
            self.problems.push(problem);
        }
        for (index, item) in items.iter().enumerate() {
            check(self, item, &format!("{path}/{index}"));
        }
    }

    fn id(&mut self, node: &Value, path: &str) {
        match node.as_str() {
            None => self.report(path, Code::ExpectedText),
            Some(text) if !is_id(text) => self.report(path, Code::InvalidId),
            Some(_) => {}
        }
    }

    fn title(&mut self, node: &Value, path: &str) {
        match node.as_str() {
            None => self.report(path, Code::ExpectedText),
            Some(text) if !is_title(text) => self.report(path, Code::InvalidText),
            Some(_) => {}
        }
    }

    fn option(&mut self, node: &Value, path: &str, options: &[&str], unknown: Code) {
        match node.as_str() {
            None => self.report(path, Code::ExpectedText),
            Some(text) if !options.contains(&text) => self.report(path, unknown),
            Some(_) => {}
        }
    }

    fn boolean(&mut self, node: &Value, path: &str) {
        if !node.is_boolean() {
            self.report(path, Code::ExpectedBoolean);
        }
    }

    fn number(&mut self, node: &Value, path: &str) {
        self.integer(node, path, limits::NUMBER);
    }

    fn integer(&mut self, node: &Value, path: &str, (min, max): Range) {
        let problem = match integer_of(node) {
            None => Problem::new(path, Code::ExpectedInteger),
            Some(number) if number < min => Problem::with_limit(path, Code::BelowMinimum, min),
            Some(number) if number > max => Problem::with_limit(path, Code::AboveMaximum, max),
            Some(_) => return,
        };
        self.problems.push(problem);
    }
}

/// The number of the field, when it is an integer in the range.
fn within(node: &Value, field: &str, (min, max): Range) -> Option<i64> {
    let number = integer_of(node.get(field)?)?;
    (min..=max).contains(&number).then_some(number)
}
