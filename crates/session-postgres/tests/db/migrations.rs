use session_core::testing::contract::digest;
use session_core::testing::fixture_session;
use session_core::{Cause, Creation, SessionStore, StoreError};
use session_postgres::testing::{DIVERGENT_HISTORIES, TestDatabase};
use session_postgres::{Migrator, PostgresStore, apply, migrate, migrator};
use sqlx::SqlSafeStr;
use sqlx::migrate::{Migration, MigrationType};

const NOT_MIGRATED: StoreError = StoreError::Unavailable(Cause::Migration);

/// The embedded migrations followed by one more.
fn migrator_with(sql: &'static str) -> Migrator {
    let mut migrations: Vec<Migration> = migrator().iter().cloned().collect();
    migrations.push(Migration::new(
        90_000_000,
        "next step".into(),
        MigrationType::Simple,
        sql.into_sql_str(),
        false,
    ));
    Migrator::with_migrations(migrations)
}

#[tokio::test]
async fn s11_only_the_explicit_migration_creates_the_schema() {
    let database = TestDatabase::create().await;
    let store = crate::store(&database);

    assert_eq!(store.ready().await, Err(NOT_MIGRATED));
    let creation = store.create(digest('A'), fixture_session(1)).await;
    assert_eq!(creation, Err(NOT_MIGRATED));
    assert_eq!(store.find(digest('A')).await, Err(NOT_MIGRATED));
    assert!(!database.has_table("example_sessions").await);
    assert!(!database.has_table("_sqlx_migrations").await);

    let migrated = migrate(&database.options()).await;

    assert!(migrated.is_ok(), "{migrated:?}");
    database.assert_migrated().await;
    assert_eq!(store.ready().await, Ok(()));
    assert_eq!(store.find(digest('A')).await, Ok(None));
}

#[tokio::test]
async fn s12_repeating_the_migration_preserves_the_history_and_the_sessions() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let creation = store.create(digest('A'), fixture_session(1)).await;
    assert_eq!(creation, Ok(Creation::Created(fixture_session(1))));
    let history = database.history().await;

    let repeated = migrate(&database.options()).await;

    assert!(repeated.is_ok(), "{repeated:?}");
    assert_eq!(database.history().await, history);
    assert_eq!(database.count_sessions().await, 1);
    let found = store.find(digest('A')).await;
    assert_eq!(found, Ok(Some(fixture_session(1))));
}

#[tokio::test]
async fn s13_a_failed_migration_leaves_nothing_behind() {
    let database = TestDatabase::create().await;
    let broken = migrator_with("CREATE TABLE half_done (id int); SELECT 1 / 0;");

    let migrated = apply(&database.options(), &broken).await;

    assert!(migrated.is_err(), "the broken migration was accepted");
    assert!(!database.has_table("half_done").await);
    database.assert_migrated().await;
    let recorded = database.number("SELECT count(*) FROM _sqlx_migrations");
    assert_eq!(recorded.await, 1);
    assert_eq!(crate::store(&database).ready().await, Ok(()));
}

#[tokio::test]
async fn s13_every_version_and_checksum_must_match() {
    for (divergence, sql) in DIVERGENT_HISTORIES {
        let database = TestDatabase::create().await;
        let expected = || migrator_with("CREATE TABLE next_step (id int)");
        let applied = apply(&database.options(), &expected()).await;
        assert!(applied.is_ok(), "{applied:?}");
        let store = PostgresStore::new(database.options(), crate::LIMITS, expected());
        assert_eq!(store.ready().await, Ok(()), "before the {divergence}");

        database.run(sql).await;
        let history = database.history().await;

        let ready = store.ready().await;
        assert_eq!(ready, Err(NOT_MIGRATED), "{divergence}");
        let creation = store.create(digest('A'), fixture_session(1)).await;
        assert_eq!(creation, Err(NOT_MIGRATED), "{divergence}");
        let found = store.find(digest('A')).await;
        assert_eq!(found, Err(NOT_MIGRATED), "{divergence}");

        let applied = apply(&database.options(), &expected()).await;
        assert!(applied.is_err(), "the {divergence} was repaired");
        assert_eq!(database.history().await, history, "{divergence}");
        assert_eq!(database.count_sessions().await, 0, "{divergence}");
    }
}
