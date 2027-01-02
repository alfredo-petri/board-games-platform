//! Needs a PostgreSQL server in `DATABASE_URL`, where each test creates its own database.

mod concurrency;
mod contract;
mod identity;
mod identity_races;
mod interruption;
mod migrations;
mod schema;

use std::time::Duration;

use session_postgres::testing::TestDatabase;
use session_postgres::{Limits, PostgresStore, migrator};

const LIMITS: Limits = Limits {
    max_connections: 4,
    acquire_timeout: Duration::from_millis(2000),
    statement_timeout: Duration::from_millis(3000),
};

fn store(database: &TestDatabase) -> PostgresStore {
    PostgresStore::new(database.options(), LIMITS, migrator())
}
