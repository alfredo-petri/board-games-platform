use session_core::testing::fixture_session;
use session_postgres::testing::{
    Barrier, TestDatabase, eventually, insert_session, wait_for_locks,
};

use crate::client::send;
use crate::server::{Api, DEFAULTS, LIVE, Limits, PATIENT, SESSION, assert_code};
use crate::{DIGEST, OTHER_REFERENCE, REFERENCE};

const FIRST_ID: &str = "00000000-0000-4000-8000-000000000001";

/// The id of the only row.
async fn stored_id(database: &TestDatabase) -> String {
    database.text("SELECT id::text FROM example_sessions").await
}

#[tokio::test]
async fn s01_s02_a_put_stores_one_row_that_every_get_returns() {
    let database = TestDatabase::migrated().await;
    let api = Api::start(database.options(), DEFAULTS).await;

    let created = api.put(REFERENCE).await;
    assert_eq!(created.status, 201);
    for _ in 0..2 {
        let found = api.get(REFERENCE).await;
        assert_eq!((found.status, &found.body), (200, &created.body));
    }

    assert_eq!(database.count_sessions().await, 1);
    assert_eq!(created.body["id"], stored_id(&database).await);
    let row = database
        .text("SELECT entry::text FROM example_sessions entry")
        .await;
    assert!(row.contains(DIGEST), "{row}");
    assert!(!row.contains(REFERENCE), "the reference was stored");
}

#[tokio::test]
async fn s04_another_instance_of_the_api_finds_the_session() {
    let database = TestDatabase::migrated().await;
    let first = Api::start(database.options(), DEFAULTS).await;
    let created = first.put(REFERENCE).await;
    assert_eq!(created.status, 201);
    let history = database.history().await;
    drop(first);

    let second = Api::start(database.options(), DEFAULTS).await;
    let found = second.get(REFERENCE).await;

    assert_eq!((found.status, &found.body), (200, &created.body));
    assert_eq!(database.history().await, history);
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s05_simultaneous_puts_create_one_session() {
    let database = TestDatabase::migrated().await;
    let barrier = Barrier::raise(&database).await;
    let mut observer = database.connect().await;
    let api = Api::start(database.options(), PATIENT).await;

    let one = api.spawn_put(REFERENCE);
    let other = api.spawn_put(REFERENCE);
    wait_for_locks(&mut observer, &["advisory", "transactionid"]).await;
    barrier.lower().await;
    let one = one.await.expect("the first PUT finishes");
    let other = other.await.expect("the second PUT finishes");
    let repeated = api.put(REFERENCE).await;

    let mut statuses = [one.status, other.status];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 201]);
    assert_eq!(one.body, other.body);
    assert_eq!((repeated.status, &repeated.body), (200, &one.body));
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s07_a_session_whose_response_was_lost_is_found() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    let api = Api::start(database.options(), DEFAULTS).await;

    let unread = send(api.address, "PUT", SESSION, Some(REFERENCE)).await;
    eventually("the session is confirmed", async || {
        let rows = database.count_sessions().await;
        rows == 1
    })
    .await;
    drop(unread);
    let found = api.get(REFERENCE).await;

    assert_eq!(found.status, 200);
    assert_eq!(found.body["id"], stored_id(&database).await);
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s08_a_repeated_put_waits_for_the_first_one_and_returns_its_session() {
    let database = TestDatabase::migrated().await;
    let barrier = Barrier::raise(&database).await;
    let mut observer = database.connect().await;
    let api = Api::start(database.options(), PATIENT).await;

    let first = send(api.address, "PUT", SESSION, Some(REFERENCE)).await;
    wait_for_locks(&mut observer, &["advisory"]).await;
    drop(first);
    assert_code(&api.get(REFERENCE).await, 404, "session_not_found");

    let second = api.spawn_put(REFERENCE);
    wait_for_locks(&mut observer, &["advisory", "transactionid"]).await;
    barrier.lower().await;
    let second = second.await.expect("the second PUT finishes");

    assert_eq!(second.status, 200);
    assert_eq!(database.count_sessions().await, 1);
    assert_eq!(second.body["id"], stored_id(&database).await);
    let found = api.get(REFERENCE).await;
    assert_eq!((found.status, &found.body), (200, &second.body));
}

#[tokio::test]
async fn s08_a_repeated_put_creates_the_session_when_the_first_one_is_cancelled() {
    let database = TestDatabase::migrated().await;
    let barrier = Barrier::raise(&database).await;
    let mut observer = database.connect().await;
    let api = Api::start(database.options(), PATIENT).await;

    let first = send(api.address, "PUT", SESSION, Some(REFERENCE)).await;
    wait_for_locks(&mut observer, &["advisory"]).await;
    drop(first);
    assert_code(&api.get(REFERENCE).await, 404, "session_not_found");

    let second = api.spawn_put(REFERENCE);
    let waiting = wait_for_locks(&mut observer, &["advisory", "transactionid"]).await;
    let cancelled = sqlx::query("SELECT pg_cancel_backend($1)")
        .bind(waiting[0])
        .execute(&mut observer)
        .await;
    assert!(cancelled.is_ok(), "{cancelled:?}");
    let held = wait_for_locks(&mut observer, &["advisory"]).await;
    assert_eq!(held, [waiting[1]], "the second insertion is held");
    barrier.lower().await;
    let second = second.await.expect("the second PUT finishes");

    assert_eq!(second.status, 201);
    assert_eq!(database.count_sessions().await, 1);
    assert_eq!(second.body["id"], stored_id(&database).await);
}

#[tokio::test]
async fn s08_a_put_blocked_beyond_its_limit_does_not_claim_a_creation() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    let limits = Limits {
        statement: 400,
        ..DEFAULTS
    };
    let api = Api::start(database.options(), limits).await;
    let mut writer = database.connect().await;
    let digest = session_core::testing::contract::digest('A');
    let reference = "A".repeat(43);

    let begun = sqlx::raw_sql("BEGIN").execute(&mut writer).await;
    assert!(begun.is_ok(), "{begun:?}");
    let inserted = insert_session(&mut writer, digest.as_bytes(), &fixture_session(1)).await;
    assert!(inserted.is_ok(), "{inserted:?}");
    let blocked = api.put(&reference).await;
    let checked = api.get(&reference).await;
    let committed = sqlx::raw_sql("COMMIT").execute(&mut writer).await;
    assert!(committed.is_ok(), "{committed:?}");
    let found = api.get(&reference).await;

    assert_code(&blocked, 503, "service_unavailable");
    assert_code(&checked, 404, "session_not_found");
    assert_eq!(found.status, 200);
    assert_eq!(found.body["id"], FIRST_ID);
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s14_an_unknown_reference_has_no_session_and_writes_no_row() {
    let database = TestDatabase::migrated().await;
    let api = Api::start(database.options(), DEFAULTS).await;
    assert_eq!(api.status(LIVE).await, 200);

    let unknown = api.get(OTHER_REFERENCE).await;

    assert_code(&unknown, 404, "session_not_found");
    assert_eq!(database.count_sessions().await, 0);
}
