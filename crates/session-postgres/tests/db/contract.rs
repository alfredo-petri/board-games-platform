use session_postgres::PostgresStore;
use session_postgres::testing::TestDatabase;

struct Context {
    store: PostgresStore,
    _database: TestDatabase,
}

async fn setup() -> Context {
    let database = TestDatabase::migrated().await;
    Context {
        store: crate::store(&database),
        _database: database,
    }
}

session_core::session_store_contract!(setup);
