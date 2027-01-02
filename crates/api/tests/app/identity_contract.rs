use identity_core::testing::{NOW_MS, Rows, StoredInvite, StoredVisit};
use serde_json::{Value, json};
use session_core::StoreError;

use crate::contract::{expected, fixtures, text};
use crate::openapi::{METHODS, OpenApi};
use crate::support::{Fault, Reply};
use crate::visits::{TestVisits, app, call};

const DOCUMENT: &str = "identity.openapi.yaml";
const FOLDER: &str = "identity";

/// The rows that lead to the response of the fixture.
async fn prepare(name: &str) -> TestVisits {
    let visits = TestVisits::default();
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    match name {
        "enter-created" => visits.rows().put_invite(&invite).await,
        "enter-invite-expired" => {
            let expired = StoredInvite {
                expires_at_ms: NOW_MS,
                ..invite
            };
            visits.rows().put_invite(&expired).await;
        }
        "enter-invite-invalid" => {}
        "enter-visit-active" => {
            visits.rows().put_both(&invite, &visit).await;
            visits.rows().put_invite(&StoredInvite::new(2, 'D')).await;
        }
        "enter-unconfirmed" => visits.fail_with(Fault::Fails(StoreError::Unconfirmed)),
        "read-internal-error" => visits.fail_with(Fault::Fails(StoreError::Internal)),
        _ => visits.rows().put_both(&invite, &visit).await,
    }
    visits
}

async fn exchange(visits: &TestVisits, request: &Value) -> Reply {
    let headers = request["headers"].as_object().expect("the headers");
    let headers: Vec<(&str, &str)> = headers
        .iter()
        .flat_map(|(name, values)| {
            let values = values.as_array().expect("the occurrences");
            values.iter().map(|value| (name.as_str(), text(value)))
        })
        .collect();
    let body = request.get("body").map(Value::to_string);
    let target = (text(&request["method"]), text(&request["path"]));
    call(&app(visits), target, &headers, &body.unwrap_or_default()).await
}

#[tokio::test]
async fn i23_the_api_answers_every_fixture_as_the_contract_declares() {
    let contract = OpenApi::load(DOCUMENT);
    let mut problems = Vec::new();

    for (name, fixture) in fixtures(FOLDER) {
        let request = &fixture["request"];
        let expected = expected(&fixture);

        let reply = exchange(&prepare(&name).await, request).await;

        let (method, path) = (text(&request["method"]), text(&request["path"]));
        if let Err(problem) = contract.check(method, path, &reply) {
            problems.push(format!("{name}: {problem}"));
        }
        let (mut received, mut declared) = (reply.headers.clone(), expected.headers.clone());
        // Only the length is not part of the contract.
        received.retain(|(header, _)| header != "content-length");
        received.sort();
        declared.sort();
        if (reply.status, &reply.body) != (expected.status, &expected.body) {
            problems.push(format!("{name}: {} {}", reply.status, reply.body));
        }
        if received != declared {
            problems.push(format!("{name}: {received:?} instead of {declared:?}"));
        }
    }

    assert!(problems.is_empty(), "{problems:#?}");
}

#[tokio::test]
async fn i23_the_api_serves_exactly_the_declared_operations() {
    let contract = OpenApi::load(DOCUMENT);
    let app = app(&TestVisits::default());

    for (path, declared) in contract.operations() {
        for method in METHODS {
            let reply = call(&app, (method, path), &[], "").await;
            if declared.contains(&method) {
                let refused = [401, 403].contains(&reply.status);
                assert!(refused, "{method} {path}: {}", reply.status);
                assert_eq!(contract.check(method, path, &reply), Ok(()));
                continue;
            }
            assert_eq!(reply.status, 405, "{method} {path}");
            assert_eq!(reply.header("allow"), [declared.join(", ")]);
            if method == "HEAD" {
                assert_eq!(reply.body, Value::Null, "{path}");
            } else {
                assert_eq!(contract.check(method, path, &reply), Ok(()));
            }
        }
    }
}

type Change = fn(&mut Reply);

const DIVERGENCES: [(&str, &str, Change); 12] = [
    ("another status", "enter-created", |reply| {
        reply.status = 202;
    }),
    ("another code", "enter-invite-invalid", |reply| {
        reply.body = json!({ "code": "invite_expired" });
    }),
    ("extra field", "read-active", |reply| {
        reply.body["id"] = json!("00000000-0000-4000-8000-000000000001");
    }),
    ("missing field", "read-active", |reply| {
        let fields = reply.body.as_object_mut();
        fields.expect("the visit").remove("expiresAt");
    }),
    ("impossible date", "read-active", |reply| {
        reply.body["expiresAt"] = json!("2027-02-30T12:00:00.123Z");
    }),
    ("nickname too long", "rename-saved", |reply| {
        reply.body["nickname"] = json!("a".repeat(31));
    }),
    (
        "nickname that ends in a line break",
        "rename-saved",
        |reply| {
            reply.body["nickname"] = json!("Bia\n");
        },
    ),
    (
        "nickname that starts with a space",
        "rename-saved",
        |reply| {
            reply.body["nickname"] = json!(" Bia");
        },
    ),
    ("no cookie", "enter-created", |reply| {
        reply.headers.retain(|(name, _)| name != "set-cookie");
    }),
    ("cookie that a page can read", "enter-created", |reply| {
        for (name, value) in &mut reply.headers {
            if name == "set-cookie" {
                *value = value.replace("HttpOnly; ", "");
            }
        }
    }),
    ("cookie kept after leaving", "leave-erased", |reply| {
        for (name, value) in &mut reply.headers {
            if name == "set-cookie" {
                *value = value.replace("Max-Age=0", "Max-Age=60");
            }
        }
    }),
    ("no Cache-Control", "read-session-required", |reply| {
        reply.headers.retain(|(name, _)| name != "cache-control");
    }),
];

/// Proves the check of the contract: it accepts every fixture and refuses each divergence.
#[test]
fn i23_the_check_of_the_contract_refuses_each_divergence() {
    let contract = OpenApi::load(DOCUMENT);
    let fixtures = fixtures(FOLDER);
    let check = |fixture: &Value, reply: &Reply| {
        let request = &fixture["request"];
        contract.check(text(&request["method"]), text(&request["path"]), reply)
    };

    for (name, fixture) in &fixtures {
        assert_eq!(check(fixture, &expected(fixture)), Ok(()), "{name}");
    }
    for (divergence, source, change) in DIVERGENCES {
        let found = fixtures.iter().find(|(name, _)| name == source);
        let (_, fixture) = found.expect("the fixture exists");
        let mut reply = expected(fixture);
        change(&mut reply);
        assert!(check(fixture, &reply).is_err(), "{divergence}");
    }
}
