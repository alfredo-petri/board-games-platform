use std::collections::HashMap;

use serde_json::Value;

use crate::cycles::{Uses, computed_in};
use crate::limits;
use crate::problem::{Code, Problem};
use crate::rules::{evaluated, items, operations};

/// The limits of the collections and of the whole document, except the operations.
pub fn check(spec: &Value) -> Vec<Problem> {
    let mut problems = Vec::new();
    let actions = items(&spec["actions"], "/actions");
    let phases = items(&spec["phases"], "/phases");
    if phases.len() > limits::PHASES {
        problems.push(too_many("/phases", limits::PHASES));
    }
    if actions.len() > limits::ACTIONS {
        problems.push(too_many("/actions", limits::ACTIONS));
    }
    for (_, item, path) in actions.iter().chain(&phases) {
        let effects = item["effects"].as_array().map_or(0, Vec::len);
        if effects > limits::EFFECTS {
            problems.push(too_many(&format!("{path}/effects"), limits::EFFECTS));
        }
    }
    let repeats: i64 = phases
        .iter()
        .filter_map(|(_, phase, _)| phase["next"]["max"].as_i64())
        .sum();
    if repeats > limits::REPEATS {
        let code = Code::TooManyRepeats;
        problems.push(Problem::with_limit("/phases", code, limits::REPEATS));
    }
    let pieces: i64 = items(&spec["components"], "/components")
        .iter()
        .filter_map(|(_, component, _)| component["count"].as_i64())
        .sum();
    if pieces > limits::PIECES {
        let code = Code::TooManyPieces;
        problems.push(Problem::with_limit("/components", code, limits::PIECES));
    }
    problems
}

fn too_many(path: &str, limit: usize) -> Problem {
    Problem::with_count(path, Code::TooManyItems, limit)
}

/// What a match evaluates, with each computed value counted again at each use. There is no cycle.
pub fn check_operations(spec: &Value, uses: &Uses<'_>) -> Vec<Problem> {
    let costs = costs(spec, uses);
    let mut total = 0;
    for (rule, _) in evaluated(spec) {
        total = capped(total + cost(rule, &costs));
    }
    if total <= limits::OPERATIONS {
        return Vec::new();
    }
    let code = Code::TooManyOperations;
    vec![Problem::with_count("", code, limits::OPERATIONS)]
}

/// One more than the limit says enough. Without this, the sum would go beyond any integer.
fn capped(amount: usize) -> usize {
    amount.min(limits::OPERATIONS + 1)
}

fn cost(rule: &Value, costs: &HashMap<&str, usize>) -> usize {
    let mut total = capped(operations(rule, "").len());
    for name in computed_in(rule) {
        total = capped(total + costs.get(name).copied().unwrap_or(0));
    }
    total
}

/// Costs each computed value once, after the ones it uses. A long chain must not recurse deeply.
fn costs<'a>(spec: &Value, uses: &Uses<'a>) -> HashMap<&'a str, usize> {
    let mut users: Uses<'a> = HashMap::new();
    let mut missing: HashMap<&'a str, usize> = HashMap::new();
    let mut ready: Vec<&'a str> = Vec::new();
    for (name, used) in uses {
        missing.insert(*name, used.len());
        if used.is_empty() {
            ready.push(*name);
        }
        for other in used {
            users.entry(*other).or_default().push(*name);
        }
    }
    let mut costs = HashMap::new();
    while let Some(name) = ready.pop() {
        let own = cost(&spec["computed"][name], &costs);
        costs.insert(name, own);
        for user in users.get(name).into_iter().flatten() {
            if let Some(left) = missing.get_mut(*user) {
                *left -= 1;
                if *left == 0 {
                    ready.push(*user);
                }
            }
        }
    }
    costs
}
