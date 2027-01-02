use std::time::Duration;

use session_core::{Cause, StoreError};
use sqlx::Postgres;
use sqlx::pool::PoolConnection;
use sqlx::postgres::{PgConnection, PgPool};
use tokio::time::timeout;

/// A connection of the pool for a single operation.
///
/// Dropping it before the release means that the operation was interrupted. The connection then
/// closes, because its statement may still be running, and its place in the pool is free at once.
pub struct Lease {
    connection: Option<PoolConnection<Postgres>>,
    release_limit: Duration,
}

impl Lease {
    pub async fn acquire(pool: &PgPool) -> Result<Self, StoreError> {
        let connection = pool.acquire().await;
        let connection = connection.map_err(|_| StoreError::Unavailable(Cause::Connection))?;
        Ok(Self {
            connection: Some(connection),
            release_limit: pool.options().get_acquire_timeout(),
        })
    }

    pub fn connection(&mut self) -> &mut PgConnection {
        let connection = self.connection.as_deref_mut();
        connection.expect("the connection is there until the release")
    }

    /// Makes the connection available again, after an operation that reached its end.
    pub fn release(mut self) {
        if let Some(mut connection) = self.connection.take() {
            // SQLx first asks the server whether the connection still works, and would wait for
            // the answer without a limit.
            let returned = connection.return_to_pool();
            tokio::spawn(timeout(self.release_limit, returned));
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(connection) = self.connection.take() {
            drop(connection.detach());
        }
    }
}
