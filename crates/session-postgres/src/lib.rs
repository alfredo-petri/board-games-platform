//! The PostgreSQL adapter of the storages, with the migrations that they share.

mod identity;
mod lease;
mod migrations;
mod store;
#[cfg(feature = "testing")]
pub mod testing;

use std::time::Duration;

pub use sqlx::migrate::Migrator;
pub use sqlx::postgres::PgConnectOptions;

pub use crate::migrations::{apply, migrate, migrator};
pub use crate::store::PostgresStore;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_connections: u32,
    pub acquire_timeout: Duration,
    /// Enforced by PostgreSQL on each statement, including the wait for locks.
    pub statement_timeout: Duration,
}
