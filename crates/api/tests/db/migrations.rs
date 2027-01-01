use session_postgres::testing::{DIVERGENT_HISTORIES, TestDatabase};

use crate::REFERENCE;
use crate::program::finish;
use crate::server::{Api, DEFAULTS, LIVE, READY, assert_code};

/// Runs the command `migrate` of the binary.
async fn migrate(database: &TestDatabase) -> (bool, String) {
    let url = database.url();
    finish("migrate", &[("DATABASE_URL", url.as_str())]).await
}

#[tokio::test]
async fn s11_the_api_waits_for_the_explicit_migration() {
    let database = TestDatabase::create().await;
    let api = Api::start(database.options(), DEFAULTS).await;

    assert_eq!(api.status(LIVE).await, 200);
    assert_eq!(api.status(READY).await, 503);
    assert_code(&api.put(REFERENCE).await, 503, "service_unavailable");
    assert_code(&api.get(REFERENCE).await, 503, "service_unavailable");
    let tables = database.number("SELECT count(*) FROM pg_tables WHERE schemaname = 'public'");
    assert_eq!(tables.await, 0, "the API changed the schema");

    let (succeeded, written) = migrate(&database).await;
    assert!(succeeded, "{written}");

    assert_eq!(api.status(READY).await, 200);
    assert_code(&api.get(REFERENCE).await, 404, "session_not_found");
}

#[tokio::test]
async fn s12_migrating_again_changes_nothing() {
    let database = TestDatabase::create().await;
    let (succeeded, written) = migrate(&database).await;
    assert!(succeeded, "{written}");
    database.assert_migrated().await;
    let history = database.history().await;
    let api = Api::start(database.options(), DEFAULTS).await;
    let created = api.put(REFERENCE).await;
    assert_eq!(created.status, 201);

    let (succeeded, written) = migrate(&database).await;

    assert!(succeeded, "{written}");
    assert_eq!(database.history().await, history);
    let found = api.get(REFERENCE).await;
    assert_eq!((found.status, &found.body), (200, &created.body));
    assert_eq!(database.count_sessions().await, 1);
}

#[tokio::test]
async fn s13_a_divergent_history_blocks_the_api_and_is_not_repaired() {
    for (divergence, sql) in DIVERGENT_HISTORIES {
        let database = TestDatabase::migrated().await;
        let api = Api::start(database.options(), DEFAULTS).await;
        assert_eq!(api.status(READY).await, 200, "before the {divergence}");

        database.run(sql).await;
        let history = database.history().await;

        assert_eq!(api.status(READY).await, 503, "{divergence}");
        assert_eq!(api.put(REFERENCE).await.status, 503, "{divergence}");
        assert_eq!(api.get(REFERENCE).await.status, 503, "{divergence}");
        let (succeeded, _) = migrate(&database).await;
        assert!(!succeeded, "the {divergence} was repaired");
        assert_eq!(database.history().await, history, "{divergence}");
        assert_eq!(database.count_sessions().await, 0, "{divergence}");
    }
}
