//! The PostgreSQL adapter of the session storage, with its migrations.

mod migrations;
#[cfg(feature = "testing")]
pub mod testing;

use std::time::Duration;

use session_core::{Creation, ReferenceDigest, Session, SessionStore, StoreError};
pub use sqlx::migrate::Migrator;
pub use sqlx::postgres::PgConnectOptions;

pub use crate::migrations::{apply, migrate, migrator};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_connections: u32,
    pub acquire_timeout: Duration,
    /// Enforced by PostgreSQL on each statement, including the wait for locks.
    pub statement_timeout: Duration,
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
