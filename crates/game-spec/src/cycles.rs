use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::problem::{Code, Problem};
use crate::rules::{items, operations, text};

/// The names of the computed values that each one uses, once for each use.
pub type Uses<'a> = HashMap<&'a str, Vec<&'a str>>;

pub fn uses(spec: &Value) -> Uses<'_> {
    items(&spec["computed"], "/computed")
        .into_iter()
        .map(|(name, value, _)| (name, computed_in(value)))
        .collect()
}

pub fn computed_in(rule: &Value) -> Vec<&str> {
    operations(rule, "")
        .into_iter()
        .filter(|(operation, _)| operation["op"] == "computed")
        .map(|(operation, _)| text(operation, "id"))
        .collect()
}

/// The computed values that depend on themselves, not those that only use one of them.
pub fn check_computed(uses: &Uses<'_>) -> Vec<Problem> {
    let looping = uses.keys().filter(|name| depends_on_itself(name, uses));
    looping
        .map(|name| Problem::new(format!("/computed/{name}"), Code::ComputedCycle))
        .collect()
}

fn depends_on_itself(name: &str, uses: &Uses<'_>) -> bool {
    let mut seen = HashSet::new();
    let mut pending = uses[name].clone();
    while let Some(used) = pending.pop() {
        if used == name {
            return true;
        }
        if seen.insert(used) {
            pending.extend(uses.get(used).into_iter().flatten());
        }
    }
    false
}

/// The phase that comes next without a limit, and the field that says so.
type Follower<'a> = (Option<&'a str>, &'static str);

/// The phases that come back to themselves without going through a repetition, which has a maximum.
pub fn check_phases(spec: &Value) -> Vec<Problem> {
    let phases = items(&spec["phases"], "/phases");
    let followers: HashMap<&str, Follower<'_>> = phases
        .iter()
        .map(|(name, phase, _)| (*name, follower(&phase["next"])))
        .collect();
    let mut problems = Vec::new();
    for (name, (_, field)) in &followers {
        if comes_back(name, &followers) {
            let path = format!("/phases/{name}/{field}");
            problems.push(Problem::new(path, Code::UnboundedCycle));
        }
    }
    problems
}

fn follower(next: &Value) -> Follower<'_> {
    if next.is_object() {
        (next["then"].as_str(), "next/then")
    } else {
        (next.as_str(), "next")
    }
}

fn comes_back(name: &str, followers: &HashMap<&str, Follower<'_>>) -> bool {
    let after = |name: &str| followers.get(name).and_then(|(next, _)| *next);
    let mut current = after(name);
    // A path longer than the number of phases goes around a cycle that does not include this one.
    for _ in followers {
        match current {
            Some(next) if next == name => return true,
            Some(next) => current = after(next),
            None => return false,
        }
    }
    false
}
