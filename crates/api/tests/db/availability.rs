use std::time::Duration;

use api::config::LogLevel;
use session_postgres::testing::{Barrier, TestDatabase, eventually, wait_for_locks};
use sqlx::postgres::PgConnection;
use tokio::net::TcpListener;
use tokio::time::Instant;

use crate::logs::Logs;
use crate::proxy::Proxy;
use crate::server::{Api, DEFAULTS, LIVE, Limits, READY, assert_code};
use crate::{DIGEST, REFERENCE};

/// What a busy machine may add to a deadline without hiding a wait that has no limit.
const TOLERANCE: Duration = Duration::from_millis(1000);

#[track_caller]
fn assert_within(started: Instant, limits: Limits) {
    let elapsed = started.elapsed();
    let limit = Duration::from_millis(limits.request);
    assert!(elapsed < limit + TOLERANCE, "took {elapsed:?}");
}

/// Blocks every other use of the table until the transaction of the connection ends.
async fn lock_table(connection: &mut PgConnection) {
    sqlx::raw_sql("BEGIN; LOCK TABLE example_sessions IN ACCESS EXCLUSIVE MODE")
        .execute(connection)
        .await
        .expect("lock the table");
}

#[tokio::test]
async fn s09_the_api_starts_and_answers_without_a_database() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("find a port");
    let port = listener.local_addr().expect("read the address").port();
    drop(listener);
    let database = session_postgres::PgConnectOptions::new_without_pgpass()
        .host("127.0.0.1")
        .port(port);
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let api = Api::start(database, DEFAULTS).await;
    let started = Instant::now();

    assert_eq!(api.status(LIVE).await, 200);
    let ready = api.request("GET", READY, None).await;
    let created = api.put(REFERENCE).await;
    let found = api.get(REFERENCE).await;

    assert_within(started, DEFAULTS);
    for reply in [ready, created, found] {
        assert_code(&reply, 503, "service_unavailable");
    }
    assert_eq!(logs.categories(), ["connection"; 3]);
}

#[tokio::test]
async fn s09_a_blocked_statement_ends_and_leaves_no_lock() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    let mut observer = database.connect().await;
    let mut blocker = database.connect().await;
    lock_table(&mut blocker).await;
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let limits = Limits {
        statement: 300,
        ..DEFAULTS
    };
    let api = Api::start(database.options(), limits).await;
    let started = Instant::now();

    let created = api.put(REFERENCE).await;
    let found = api.get(REFERENCE).await;

    assert_within(started, limits);
    assert_code(&created, 503, "service_unavailable");
    assert_code(&found, 503, "service_unavailable");
    assert_eq!(api.status(LIVE).await, 200);
    assert_eq!(logs.categories(), ["statement"; 2]);
    wait_for_locks(&mut observer, &[]).await;

    let released = sqlx::raw_sql("ROLLBACK").execute(&mut blocker).await;
    assert!(released.is_ok(), "{released:?}");
    assert_eq!(api.put(REFERENCE).await.status, 201);
}

#[tokio::test]
async fn s09_a_silent_database_interrupts_the_put_and_its_connection_is_discarded() {
    let database = TestDatabase::migrated().await;
    let barrier = Barrier::raise(&database).await;
    let mut observer = database.connect().await;
    let proxy = Proxy::start(&database.options()).await;
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    // With a single connection, keeping the silent one would block every later request.
    let limits = Limits {
        connections: 1,
        acquire: 500,
        statement: 1000,
        request: 1500,
    };
    let api = Api::start(proxy.options(&database.options()), limits).await;
    let started = Instant::now();

    let silenced = api.spawn_put(REFERENCE);
    wait_for_locks(&mut observer, &["advisory"]).await;
    proxy.silence();
    let silenced = silenced.await.expect("the PUT finishes");
    assert_within(started, limits);
    assert_code(&silenced, 503, "service_unavailable");

    eventually("the task ends as unconfirmed", async || {
        let text = logs.text();
        text.contains("category=unconfirmed")
    })
    .await;
    let ceiling = Duration::from_millis(limits.request + limits.statement);
    let elapsed = started.elapsed();
    assert!(elapsed >= ceiling, "the task ended after {elapsed:?}");
    assert!(elapsed < ceiling + TOLERANCE, "it ended after {elapsed:?}");

    // PostgreSQL ended the insertion at the limit of the statement.
    wait_for_locks(&mut observer, &[]).await;
    barrier.lower().await;
    proxy.relay();
    assert_eq!(api.put(REFERENCE).await.status, 201);
    assert_eq!(api.get(REFERENCE).await.status, 200);
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s09_a_write_whose_response_is_held_leaves_nothing_open_and_is_found() {
    let database = TestDatabase::migrated().await;
    let barrier = Barrier::raise(&database).await;
    let mut observer = database.connect().await;
    let proxy = Proxy::start(&database.options()).await;
    let limits = Limits {
        connections: 4,
        acquire: 500,
        statement: 1000,
        request: 1500,
    };
    let api = Api::start(proxy.options(&database.options()), limits).await;

    let held = api.spawn_put(REFERENCE);
    let writer = wait_for_locks(&mut observer, &["advisory"]).await;
    proxy.hold_responses();
    barrier.lower().await;
    let held = held.await.expect("the PUT finishes");
    assert_code(&held, 503, "service_unavailable");

    let open: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM pg_locks WHERE pid = $1)
            + (SELECT count(*) FROM pg_stat_activity WHERE pid = $1 AND xact_start IS NOT NULL)",
    )
    .bind(writer[0])
    .fetch_one(&mut observer)
    .await
    .expect("observe the connection of the insertion");
    assert_eq!(open, 0, "a transaction or a lock remains");

    proxy.relay();
    let repeated = api.put(REFERENCE).await;
    assert_eq!(repeated.status, 200);
    let stored = database.text("SELECT id::text FROM example_sessions");
    assert_eq!(repeated.body["id"], stored.await);
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s09_requests_without_a_free_connection_end_within_the_deadline() {
    let database = TestDatabase::migrated().await;
    let barrier = Barrier::raise(&database).await;
    let mut observer = database.connect().await;
    let limits = Limits {
        connections: 1,
        acquire: 300,
        statement: 3000,
        request: 5000,
    };
    let api = Api::start(database.options(), limits).await;

    let busy = api.spawn_put(REFERENCE);
    wait_for_locks(&mut observer, &["advisory"]).await;
    let started = Instant::now();
    let (found, ready) = tokio::join!(api.get(REFERENCE), api.status(READY));
    let elapsed = started.elapsed();
    barrier.lower().await;
    let busy = busy.await.expect("the PUT finishes");

    assert_code(&found, 503, "service_unavailable");
    assert_eq!(ready, 503);
    let limit = Duration::from_millis(limits.acquire) + TOLERANCE;
    assert!(elapsed < limit, "took {elapsed:?}");
    assert_eq!(busy.status, 201);
    assert_eq!(api.get(REFERENCE).await.status, 200);
}

#[tokio::test]
async fn s10_the_same_process_recovers_when_the_database_returns() {
    let database = TestDatabase::migrated().await;
    let proxy = Proxy::start(&database.options()).await;
    let api = Api::start(proxy.options(&database.options()), DEFAULTS).await;
    let created = api.put(REFERENCE).await;
    assert_eq!(created.status, 201);
    assert_eq!(api.status(READY).await, 200);

    proxy.refuse();
    let started = Instant::now();
    assert_code(&api.get(REFERENCE).await, 503, "service_unavailable");
    assert_eq!(api.status(READY).await, 503);
    assert_eq!(api.status(LIVE).await, 200);
    assert_within(started, DEFAULTS);

    proxy.relay();
    assert_eq!(api.status(READY).await, 200);
    let found = api.get(REFERENCE).await;
    assert_eq!((found.status, &found.body), (200, &created.body));
}

#[tokio::test]
async fn s19_an_error_of_the_driver_shows_neither_its_message_nor_the_data() {
    const MARKER: &str = "synthetic-marker-7f3a";
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    database
        .run(
            "CREATE FUNCTION fail_insertion() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 RAISE EXCEPTION 'synthetic-marker-7f3a in %', NEW;
             END
             $$;
             CREATE TRIGGER fail_insertion BEFORE INSERT ON example_sessions
                 FOR EACH ROW EXECUTE FUNCTION fail_insertion();",
        )
        .await;
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let api = Api::start(database.options(), DEFAULTS).await;

    let failed = api.put(REFERENCE).await;

    assert_code(&failed, 500, "internal_error");
    let text = logs.text();
    for data in [MARKER, REFERENCE, DIGEST, "INSERT", "P0001"] {
        assert!(!text.contains(data), "the diagnostics show {data}: {text}");
    }
    assert_eq!(logs.categories(), ["internal"]);
    assert_eq!(database.count_sessions().await, 0);
}
