use std::time::Duration;

use session_core::testing::contract::digest;
use session_core::testing::fixture_session;
use session_core::{Cause, Creation, SessionStore, StoreError};
use session_postgres::testing::{TestDatabase, eventually, wait_for_locks};
use session_postgres::{Limits, PostgresStore, migrator};
use tokio::net::TcpListener;
use tokio::time::Instant;

const LOCK_TABLE: &str = "BEGIN; LOCK TABLE example_sessions IN ACCESS EXCLUSIVE MODE";

#[tokio::test]
async fn s09_postgresql_ends_a_blocked_statement_at_its_own_limit() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    let mut observer = database.connect().await;
    let mut blocker = database.connect().await;
    let locked = sqlx::raw_sql(LOCK_TABLE).execute(&mut blocker).await;
    assert!(locked.is_ok(), "{locked:?}");
    let limits = Limits {
        statement_timeout: Duration::from_millis(300),
        ..crate::LIMITS
    };
    let store = PostgresStore::new(database.options(), limits, migrator());

    let started = Instant::now();
    let creation = store.create(digest('A'), fixture_session(1)).await;
    let found = store.find(digest('A')).await;

    let blocked = StoreError::Unavailable(Cause::Statement);
    assert_eq!(creation, Err(blocked));
    assert_eq!(found, Err(blocked));
    assert!(started.elapsed() >= Duration::from_millis(600));
    wait_for_locks(&mut observer, &[]).await;

    let released = sqlx::raw_sql("ROLLBACK").execute(&mut blocker).await;
    assert!(released.is_ok(), "{released:?}");
    let creation = store.create(digest('A'), fixture_session(1)).await;
    assert_eq!(creation, Ok(Creation::Created(fixture_session(1))));
}

#[tokio::test]
async fn s09_an_interrupted_operation_discards_its_connection() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    let mut observer = database.connect().await;
    let mut blocker = database.connect().await;
    let locked = sqlx::raw_sql(LOCK_TABLE).execute(&mut blocker).await;
    assert!(locked.is_ok(), "{locked:?}");
    let limits = Limits {
        max_connections: 1,
        ..crate::LIMITS
    };
    let store = PostgresStore::new(database.options(), limits, migrator());

    let interrupted = store.clone();
    let creation = tokio::spawn(async move {
        let _ = interrupted.create(digest('A'), fixture_session(1)).await;
    });
    let blocked = wait_for_locks(&mut observer, &["relation"]).await;
    creation.abort();
    let released = sqlx::raw_sql("ROLLBACK").execute(&mut blocker).await;
    assert!(released.is_ok(), "{released:?}");

    eventually("the interrupted connection closes", async || {
        let open: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT FROM pg_stat_activity WHERE pid = $1)")
                .bind(blocked[0])
                .fetch_one(&mut observer)
                .await
                .expect("look for the connection");
        !open
    })
    .await;
    assert_eq!(store.ready().await, Ok(()));
}

#[tokio::test]
async fn s09_an_unreachable_server_is_unavailable_within_the_limit_to_acquire() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("find a port");
    let port = listener.local_addr().expect("read the port").port();
    drop(listener);
    let server = session_postgres::PgConnectOptions::new_without_pgpass()
        .host("127.0.0.1")
        .port(port);
    let limits = Limits {
        acquire_timeout: Duration::from_millis(300),
        ..crate::LIMITS
    };
    let store = PostgresStore::new(server, limits, migrator());
    let unreachable = StoreError::Unavailable(Cause::Connection);

    let started = Instant::now();
    assert_eq!(store.ready().await, Err(unreachable));
    let creation = store.create(digest('A'), fixture_session(1)).await;
    assert_eq!(creation, Err(unreachable));
    assert_eq!(store.find(digest('A')).await, Err(unreachable));

    assert!(started.elapsed() < Duration::from_millis(3 * 300 + 1000));
}
