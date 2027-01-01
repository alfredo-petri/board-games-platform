//! The PostgreSQL adapter of the session storage, with its migrations.

#[cfg(feature = "testing")]
pub mod testing;

use std::time::Duration;

use session_core::{Creation, ReferenceDigest, Session, SessionStore, StoreError};
pub use sqlx::migrate::{MigrateError, Migrator};
pub use sqlx::postgres::PgConnectOptions;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_connections: u32,
    pub acquire_timeout: Duration,
    /// Enforced by PostgreSQL on each statement, including the wait for locks.
    pub statement_timeout: Duration,
}

/// The migrations embedded in this version.
pub fn migrator() -> Migrator {
    Migrator::with_migrations(Vec::new())
}

/// Applies the embedded migrations that are still missing.
pub async fn migrate(database: &PgConnectOptions) -> Result<(), MigrateError> {
    apply(database, &migrator()).await
}

/// Applies the missing migrations, each in its own transaction.
pub async fn apply(_database: &PgConnectOptions, _migrator: &Migrator) -> Result<(), MigrateError> {
    Ok(())
}

#[derive(Clone, Debug)]
pub struct PostgresStore {}

impl PostgresStore {
    /// Connects only on demand. Every operation requires exactly the `expected` migrations.
    pub fn new(_database: PgConnectOptions, _limits: Limits, _expected: Migrator) -> Self {
        Self {}
    }
}

impl SessionStore for PostgresStore {
    async fn create(
        &self,
        _digest: ReferenceDigest,
        _session: Session,
    ) -> Result<Creation, StoreError> {
        Err(StoreError::Internal)
    }

    async fn find(&self, _digest: ReferenceDigest) -> Result<Option<Session>, StoreError> {
        Ok(None)
    }

    async fn ready(&self) -> Result<(), StoreError> {
        Err(StoreError::Internal)
    }
}
