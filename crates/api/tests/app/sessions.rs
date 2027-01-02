use api::SystemSource;
use axum::body::Body;
use serde_json::json;
use session_core::testing::fixture_session;
use session_core::{Cause, Source, StoreError};

use crate::support::{
    Fault, OTHER_REFERENCE, REFERENCE, SESSION, TestStore, app, get, put, request, send,
};

#[tokio::test]
async fn s01_a_put_creates_the_session_that_the_server_draws() {
    let store = TestStore::default();
    let app = app(&store);

    let created = put(&app, REFERENCE).await;

    assert_eq!(created.status, 201);
    let session = json!({
        "id": "00000000-0000-4000-8000-000000000001",
        "name": "Brisa 42",
        "state": { "pawnColor": "blue", "square": 7 },
        "formatVersion": 1,
        "createdAt": "2027-01-01T12:00:00.123Z",
    });
    assert_eq!(created.body, session);
    created.assert_headers();
}

#[test]
fn s01_the_system_source_varies_and_follows_the_clock() {
    let now = || {
        let now = time::OffsetDateTime::now_utc();
        i64::try_from(now.unix_timestamp_nanos() / 1_000_000).expect("an instant of this age")
    };

    let before = now();
    let drawn = SystemSource.now_ms();
    let after = now();

    assert!((before..=after).contains(&drawn), "{drawn}");
    assert_ne!(SystemSource.random_bytes(), SystemSource.random_bytes());
    let mut picked: Vec<u8> = (0..1000).map(|_| SystemSource.pick(3)).collect();
    picked.sort_unstable();
    picked.dedup();
    assert_eq!(picked, [0, 1, 2]);
}

#[tokio::test]
async fn s02_reading_returns_the_same_session_and_writes_nothing() {
    let store = TestStore::default();
    let app = app(&store);
    let created = put(&app, REFERENCE).await;
    assert_eq!(created.status, 201);
    let writes = store.calls();

    let first = get(&app, REFERENCE).await;
    let second = get(&app, REFERENCE).await;

    assert_eq!((first.status, &first.body), (200, &created.body));
    assert_eq!(second, first);
    first.assert_headers();
    let calls = store.calls();
    assert!(!calls[writes.len()..].contains(&"create"), "{calls:?}");
}

#[tokio::test]
async fn s05_repeated_and_simultaneous_puts_return_one_session() {
    let store = TestStore::default();
    let app = app(&store);

    let (one, other) = tokio::join!(put(&app, REFERENCE), put(&app, REFERENCE));
    let repeated = put(&app, REFERENCE).await;

    let mut statuses = [one.status, other.status];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 201]);
    assert_eq!(one.body, other.body);
    assert_eq!((repeated.status, &repeated.body), (200, &one.body));
    repeated.assert_headers();
}

#[tokio::test]
async fn s06_a_put_that_failed_before_the_write_can_be_repeated() {
    let store = TestStore::default();
    let app = app(&store);

    store.fail_with(Fault::Fails(StoreError::Unavailable(Cause::Connection)));
    let failed = put(&app, REFERENCE).await;
    store.recover();
    let checked = get(&app, REFERENCE).await;
    let repeated = put(&app, REFERENCE).await;

    failed.assert_error(503, "service_unavailable");
    checked.assert_error(404, "session_not_found");
    assert_eq!(repeated.status, 201);
}

#[tokio::test]
async fn s14_an_invalid_reference_is_refused_before_the_storage() {
    let store = TestStore::default();
    let app = app(&store);
    let padded = format!("{REFERENCE}=");
    let joined = format!("{REFERENCE}, {REFERENCE}");
    let compact = format!("{REFERENCE},{REFERENCE}");
    let not_canonical = format!("{}B", "A".repeat(42));
    let long = "A".repeat(44);
    let cases: [&[&str]; 11] = [
        &[],
        &[""],
        &[REFERENCE, REFERENCE],
        &[REFERENCE, OTHER_REFERENCE],
        &[REFERENCE, "invalid"],
        &[&padded],
        &[&joined],
        &[&compact],
        &[&not_canonical],
        &[&long],
        // Not text in the only encoding that headers have.
        &["Referência"],
    ];

    for references in cases {
        for method in ["GET", "PUT"] {
            let reply = send(&app, request(method, SESSION, references)).await;
            reply.assert_error(400, "invalid_request");
        }
    }
    assert_eq!(store.calls(), [""; 0]);
}

#[tokio::test]
async fn s14_a_put_with_any_body_is_refused_before_the_storage() {
    let store = TestStore::default();
    let app = app(&store);

    for body in ["{}", " ", "\0", "{\"name\":\"Brisa 1\"}"] {
        let mut message = request("PUT", SESSION, &[REFERENCE]);
        *message.body_mut() = Body::from(body);
        let reply = send(&app, message).await;
        reply.assert_error(400, "invalid_request");
    }
    let mut message = request("PUT", SESSION, &[REFERENCE]);
    *message.body_mut() = Body::from(vec![b'a'; 8 * 1024 * 1024]);
    let reply = send(&app, message).await;
    reply.assert_error(400, "invalid_request");

    assert_eq!(store.calls(), [""; 0]);
}

#[tokio::test]
async fn s14_reading_an_unknown_reference_finds_and_writes_nothing() {
    let store = TestStore::default();
    let app = app(&store);

    let unknown = get(&app, OTHER_REFERENCE).await;

    unknown.assert_error(404, "session_not_found");
    assert!(!store.calls().contains(&"create"));
}

#[tokio::test]
async fn s19_an_id_that_collides_is_not_confirmed_and_reveals_nothing() {
    let store = TestStore::default();
    let app = app(&store);
    // The source also draws this id first.
    store.seed(OTHER_REFERENCE, fixture_session(1)).await;

    let collided = put(&app, REFERENCE).await;
    let checked = get(&app, REFERENCE).await;
    let other = get(&app, OTHER_REFERENCE).await;
    let repeated = put(&app, REFERENCE).await;

    collided.assert_error(503, "service_unavailable");
    checked.assert_error(404, "session_not_found");
    assert_eq!(other.status, 200);
    assert_eq!(other.body["id"], "00000000-0000-4000-8000-000000000001");
    assert_eq!(repeated.status, 201);
    assert_eq!(repeated.body["id"], "00000000-0000-4000-8000-000000000002");
}
