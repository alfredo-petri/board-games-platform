use std::fs;
use std::path::Path;

use axum::Router;
use axum::body::Body;
use serde_json::{Value, json};
use session_core::testing::fixture_session;
use session_core::{Cause, Session, StoreError};

use crate::openapi::{METHODS, OpenApi};
use crate::support::{self, Fault, Reply, TestStore};

/// The reference of the fixtures that find a session.
const ZEROS: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

const DOCUMENT: &str = "example-session.openapi.yaml";

/// The fixtures in a folder of contracts, which the client also uses, by name.
pub fn fixtures(folder: &str) -> Vec<(String, Value)> {
    let contracts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let directory = contracts.join(folder);
    let mut fixtures: Vec<(String, Value)> = fs::read_dir(directory)
        .expect("list the fixtures")
        .map(|entry| {
            let text = fs::read_to_string(entry.expect("list a fixture").path());
            let text = text.expect("read a fixture");
            let fixture: Value = serde_json::from_str(&text).expect("a JSON fixture");
            let name = fixture["name"].as_str().expect("the fixture has a name");
            (name.to_owned(), fixture)
        })
        .collect();
    fixtures.sort_by_key(|(name, _)| name.clone());
    assert!(!fixtures.is_empty());
    fixtures
}

pub fn text(value: &Value) -> &str {
    value.as_str().expect("the fixture has a text here")
}

/// The state of the storage that leads to the response of the fixture.
async fn prepare(name: &str) -> Router {
    let store = TestStore::default();
    let app = support::app(&store);
    match name {
        "get-recorded" | "put-repeated" => {
            support::put(&app, ZEROS).await;
        }
        "get-internal-error" | "put-internal-error" => {
            store.fail_with(Fault::Fails(StoreError::Internal));
        }
        "get-unavailable" | "not-ready" => {
            store.fail_with(Fault::Fails(StoreError::Unavailable(Cause::Connection)));
        }
        "put-unconfirmed" => store.fail_with(Fault::Fails(StoreError::Unconfirmed)),
        _ => {}
    }
    app
}

async fn exchange(app: &Router, request: &Value) -> Reply {
    let headers = request["headers"].as_object().expect("the headers");
    let references: Vec<&str> = headers
        .iter()
        .flat_map(|(name, values)| {
            assert_eq!(name, "Example-Session-Reference");
            values.as_array().expect("the occurrences").iter().map(text)
        })
        .collect();
    let (method, path) = (text(&request["method"]), text(&request["path"]));
    let mut message = support::request(method, path, &references);
    if let Some(body) = request.get("body") {
        *message.body_mut() = Body::from(body.to_string());
    }
    support::send(app, message).await
}

/// The response of a fixture in the form of a received one.
pub fn expected(fixture: &Value) -> Reply {
    let response = &fixture["response"];
    let headers = response["headers"].as_object().expect("the headers");
    let status = response["status"].as_u64().expect("the status");
    Reply {
        status: u16::try_from(status).expect("a short status"),
        headers: headers
            .iter()
            .map(|(name, value)| (name.to_lowercase(), text(value).to_owned()))
            .collect(),
        body: response["body"].clone(),
    }
}

#[tokio::test]
async fn s18_the_api_answers_every_fixture_as_the_contract_declares() {
    let contract = OpenApi::load(DOCUMENT);
    let mut problems = Vec::new();

    for (name, fixture) in fixtures("fixtures") {
        let request = &fixture["request"];
        let expected = expected(&fixture);
        let app = prepare(&name).await;

        let reply = exchange(&app, request).await;

        let (method, path) = (text(&request["method"]), text(&request["path"]));
        if let Err(problem) = contract.check(method, path, &reply) {
            problems.push(format!("{name}: {problem}"));
        }
        if (reply.status, &reply.body) != (expected.status, &expected.body) {
            problems.push(format!("{name}: {} {}", reply.status, reply.body));
        }
        for (header, value) in &expected.headers {
            if reply.header(header) != [value] {
                problems.push(format!("{name}: {header} is not exactly {value}"));
            }
        }
    }

    assert!(problems.is_empty(), "{problems:#?}");
}

#[tokio::test]
async fn s18_the_api_serves_exactly_the_declared_operations() {
    let contract = OpenApi::load(DOCUMENT);
    let store = TestStore::default();
    let app = support::app(&store);

    for (path, declared) in contract.operations() {
        for method in METHODS {
            // Without a reference: the method is resolved before the request is validated.
            let reply = support::send(&app, support::request(method, path, &[])).await;
            if declared.contains(&method) {
                assert_ne!(reply.status, 405, "{method} {path}");
                assert_ne!(reply.status, 404, "{method} {path}");
                assert_eq!(contract.check(method, path, &reply), Ok(()));
                continue;
            }
            assert_eq!(reply.status, 405, "{method} {path}");
            assert_eq!(reply.header("allow"), [declared.join(", ")]);
            if method == "HEAD" {
                assert_eq!(reply.body, Value::Null, "{path}");
                assert_eq!(reply.header("cache-control"), ["no-store"]);
            } else {
                assert_eq!(contract.check(method, path, &reply), Ok(()));
            }
        }
    }
}

#[tokio::test]
async fn s18_unknown_paths_are_not_missing_sessions() {
    let app = support::app(&TestStore::default());
    let paths = [
        "/",
        "/api/v1",
        "/api/v1/example-sessions",
        "/api/v2/example-session",
        "/health",
    ];
    let occurrences: [&[&str]; 3] = [&[], &["invalid"], &[ZEROS]];

    for path in paths {
        for method in ["GET", "PUT", "POST", "DELETE"] {
            for references in occurrences {
                let request = support::request(method, path, references);
                let reply = support::send(&app, request).await;
                reply.assert_error(404, "route_not_found");
            }
        }
    }
    let reply = support::send(&app, support::request("HEAD", "/unknown", &[])).await;
    assert_eq!((reply.status, &reply.body), (404, &Value::Null));
    assert_eq!(reply.header("cache-control"), ["no-store"]);
}

/// A label, the name of a fixture and a change that breaks one rule of the contract.
type Divergence = (&'static str, &'static str, fn(&mut Reply));

const DIVERGENCES: [Divergence; 18] = [
    ("undeclared status", "put-created", |reply| {
        reply.status = 202;
    }),
    ("201 to a GET", "get-recorded", |reply| {
        reply.status = 201;
    }),
    ("error as a success", "get-unknown", |reply| {
        reply.status = 200;
    }),
    ("code of another status", "put-unconfirmed", |reply| {
        reply.body["code"] = json!("internal_error");
    }),
    ("unknown code", "get-unknown", |reply| {
        reply.body["code"] = json!("gone");
    }),
    ("null body", "get-recorded", |reply| {
        reply.body = Value::Null;
    }),
    ("numeric id", "get-recorded", |reply| {
        reply.body["id"] = json!(1);
    }),
    ("text square", "get-recorded", |reply| {
        reply.body["state"]["square"] = json!("7");
    }),
    ("square zero", "get-recorded", |reply| {
        reply.body["state"]["square"] = json!(0);
    }),
    ("square twenty-one", "get-recorded", |reply| {
        reply.body["state"]["square"] = json!(21);
    }),
    ("name outside the list", "get-recorded", |reply| {
        reply.body["name"] = json!("Vento 42");
    }),
    ("instant without milliseconds", "get-recorded", |reply| {
        reply.body["createdAt"] = json!("2027-01-01T12:00:00Z");
    }),
    ("February 29 in a common year", "get-recorded", |reply| {
        reply.body["createdAt"] = json!("2027-02-29T12:00:00.123Z");
    }),
    ("extra field", "get-recorded", |reply| {
        reply.body["owner"] = json!("someone");
    }),
    ("missing field", "get-recorded", |reply| {
        let fields = reply.body.as_object_mut();
        fields.expect("the session").remove("createdAt");
    }),
    ("no Cache-Control in a health check", "live", |reply| {
        reply.headers.retain(|(name, _)| name != "cache-control");
    }),
    ("another Content-Type", "get-recorded", |reply| {
        reply.headers.retain(|(name, _)| name != "content-type");
        let html = ("content-type".to_owned(), "text/html".to_owned());
        reply.headers.push(html);
    }),
    ("no Allow", "method-not-allowed", |reply| {
        reply.headers.retain(|(name, _)| name != "allow");
    }),
];

/// Proves the check above: it accepts every fixture and refuses each isolated divergence.
#[test]
fn s18_the_check_of_the_contract_refuses_each_divergence() {
    let contract = OpenApi::load(DOCUMENT);
    let fixtures = fixtures("fixtures");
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

#[tokio::test]
async fn s18_the_instant_keeps_its_three_decimal_places() {
    let instants = [
        (0, "1970-01-01T00:00:00.000Z"),
        (1_798_804_800_007, "2027-01-01T12:00:00.007Z"),
        (1_798_804_800_120, "2027-01-01T12:00:00.120Z"),
        (1_835_438_399_999, "2028-02-29T11:59:59.999Z"),
    ];

    for (created_at_ms, expected) in instants {
        let store = TestStore::default();
        let session = Session {
            created_at_ms,
            ..fixture_session(1)
        };
        store.seed(ZEROS, session).await;

        let reply = support::get(&support::app(&store), ZEROS).await;

        assert_eq!(reply.status, 200);
        assert_eq!(reply.body["createdAt"], expected);
    }
}
