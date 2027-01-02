use session_core::Cause;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{ConnectOptions, Connection, SqlSafeStr};

const EXAMPLE_SESSIONS: &str = include_str!("../migrations/0001_create_example_sessions.sql");

/// The migrations embedded in this version.
pub fn migrator() -> Migrator {
    Migrator::with_migrations(vec![Migration::new(
        1,
        "create example sessions".into(),
        MigrationType::Simple,
        EXAMPLE_SESSIONS.into_sql_str(),
        false,
    )])
}

/// Applies the embedded migrations that are still missing.
pub async fn migrate(database: &PgConnectOptions) -> Result<(), Cause> {
    apply(database, &migrator()).await
}

/// Applies the missing migrations, each in its own transaction. Refuses a history that differs
/// from them, without repairing it.
pub async fn apply(database: &PgConnectOptions, migrator: &Migrator) -> Result<(), Cause> {
    let options = database.clone().disable_statement_logging();
    let connection = PgConnection::connect_with(&options).await;
    let mut connection = connection.map_err(|_| Cause::Connection)?;
    let applied = migrator.run(&mut connection).await;
    // A failure leaves the lock of the migrations taken until the connection ends.
    let _ = connection.close().await;
    applied.map_err(|_| Cause::Migration)
}
