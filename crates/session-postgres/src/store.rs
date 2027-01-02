use std::borrow::Cow;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use session_core::{
    Cause, Creation, PawnColor, ReferenceDigest, Session, SessionStore, State, StoreError,
};
use sqlx::ConnectOptions;
use sqlx::migrate::Migrator;
use sqlx::postgres::{PgConnectOptions, PgConnection, PgPool, PgPoolOptions};
use sqlx::types::time::OffsetDateTime;
use sqlx::types::{Json, Uuid};

use crate::Limits;
use crate::lease::Lease;

#[derive(Clone)]
pub struct PostgresStore {
    pub(crate) pool: PgPool,
    pub(crate) expected: Arc<Migrator>,
}

impl PostgresStore {
    /// Connects only on demand. Every operation requires exactly the `expected` migrations.
    ///
    /// Must be called within a Tokio runtime.
    pub fn new(database: PgConnectOptions, limits: Limits, expected: Migrator) -> Self {
        let database = database
            .options([("statement_timeout", limits.statement_timeout.as_millis())])
            .disable_statement_logging();
        let pool = PgPoolOptions::new()
            .max_connections(limits.max_connections)
            .acquire_timeout(limits.acquire_timeout)
            .connect_lazy_with(database);
        Self {
            pool,
            expected: Arc::new(expected),
        }
    }
}

impl SessionStore for PostgresStore {
    async fn create(
        &self,
        digest: ReferenceDigest,
        session: Session,
    ) -> Result<Creation, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let creation = create(lease.connection(), &self.expected, digest, session).await;
        lease.release();
        creation
    }

    async fn find(&self, digest: ReferenceDigest) -> Result<Option<Session>, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let found = find(lease.connection(), &self.expected, digest).await;
        lease.release();
        found
    }

    async fn ready(&self) -> Result<(), StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let ready = check_history(lease.connection(), &self.expected).await;
        lease.release();
        ready
    }
}

/// Requires the expected versions, all successful and with the same checksums, and no other.
pub(crate) async fn check_history(
    connection: &mut PgConnection,
    expected: &Migrator,
) -> Result<(), StoreError> {
    let applied: Vec<(i64, Vec<u8>, bool)> =
        sqlx::query_as("SELECT version, checksum, success FROM _sqlx_migrations ORDER BY version")
            .fetch_all(connection)
            .await
            .map_err(|error| match sqlstate(&error) {
                // The history does not exist or is not the one of SQLx.
                Some(code) if code.starts_with("42") => StoreError::Unavailable(Cause::Migration),
                _ => failure(&error),
            })?;
    let applied = applied
        .iter()
        .map(|(version, checksum, success)| (*version, checksum.as_slice(), *success));
    let expected = expected
        .iter()
        .map(|migration| (migration.version, &*migration.checksum, true));
    if applied.eq(expected) {
        Ok(())
    } else {
        Err(StoreError::Unavailable(Cause::Migration))
    }
}

async fn create(
    connection: &mut PgConnection,
    expected: &Migrator,
    digest: ReferenceDigest,
    session: Session,
) -> Result<Creation, StoreError> {
    check_history(connection, expected).await?;
    let created_at = instant(session.created_at_ms)?;
    let inserted: Option<Row> = sqlx::query_as(
        "INSERT INTO example_sessions
            (id, reference_digest, name, state, format_version, created_at)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT DO NOTHING
         RETURNING id, name, state, format_version, created_at",
    )
    .bind(session.id)
    .bind(digest.as_bytes().as_slice())
    .bind(session.name)
    .bind(Json(StoredState::from(session.state)))
    .bind(session.format_version)
    .bind(created_at)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| unconfirmed(&error))?;
    if let Some(row) = inserted {
        return Ok(Creation::Created(to_session(row)));
    }
    // Only a new statement sees a row that was confirmed while the insertion waited for it.
    match select(connection, digest).await? {
        Some(session) => Ok(Creation::Existing(session)),
        None => Err(StoreError::Unconfirmed),
    }
}

async fn find(
    connection: &mut PgConnection,
    expected: &Migrator,
    digest: ReferenceDigest,
) -> Result<Option<Session>, StoreError> {
    check_history(connection, expected).await?;
    select(connection, digest).await
}

async fn select(
    connection: &mut PgConnection,
    digest: ReferenceDigest,
) -> Result<Option<Session>, StoreError> {
    let row: Option<Row> = sqlx::query_as(
        "SELECT id, name, state, format_version, created_at
         FROM example_sessions
         WHERE reference_digest = $1",
    )
    .bind(digest.as_bytes().as_slice())
    .fetch_optional(connection)
    .await
    .map_err(|error| failure(&error))?;
    Ok(row.map(to_session))
}

/// The id, the name, the state, the version of the format and the instant of creation.
type Row = (Uuid, String, Json<StoredState>, i16, OffsetDateTime);

fn to_session((id, name, Json(state), format_version, created_at): Row) -> Session {
    Session {
        id,
        name,
        state: state.into(),
        format_version,
        created_at_ms: milliseconds(created_at),
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredState {
    pawn_color: StoredColor,
    square: u8,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum StoredColor {
    Blue,
    Green,
    Red,
}

impl From<State> for StoredState {
    fn from(state: State) -> Self {
        Self {
            pawn_color: match state.pawn_color {
                PawnColor::Blue => StoredColor::Blue,
                PawnColor::Green => StoredColor::Green,
                PawnColor::Red => StoredColor::Red,
            },
            square: state.square,
        }
    }
}

impl From<StoredState> for State {
    fn from(state: StoredState) -> Self {
        Self {
            pawn_color: match state.pawn_color {
                StoredColor::Blue => PawnColor::Blue,
                StoredColor::Green => PawnColor::Green,
                StoredColor::Red => PawnColor::Red,
            },
            square: state.square,
        }
    }
}

pub(crate) fn instant(since_epoch_ms: i64) -> Result<OffsetDateTime, StoreError> {
    let since_epoch_ns = i128::from(since_epoch_ms) * 1_000_000;
    OffsetDateTime::from_unix_timestamp_nanos(since_epoch_ns).map_err(|_| StoreError::Internal)
}

pub(crate) fn milliseconds(instant: OffsetDateTime) -> i64 {
    instant.unix_timestamp() * 1000 + i64::from(instant.millisecond())
}

/// The failure of a write, which may have been confirmed before the connection was lost.
pub(crate) fn unconfirmed(error: &sqlx::Error) -> StoreError {
    match failure(error) {
        StoreError::Unavailable(Cause::Connection) => StoreError::Unconfirmed,
        other => other,
    }
}

/// Keeps the kind of the failure and leaves the message of the driver behind.
pub(crate) fn failure(error: &sqlx::Error) -> StoreError {
    let cause = match (error, sqlstate(error).as_deref()) {
        (sqlx::Error::Io(_), _) => Cause::Connection,
        // The server cancelled the statement, usually at its time limit.
        (_, Some("57014")) => Cause::Statement,
        // The server is ending the connection.
        (_, Some(code)) if code.starts_with("57P") => Cause::Connection,
        _ => return StoreError::Internal,
    };
    StoreError::Unavailable(cause)
}

fn sqlstate(error: &sqlx::Error) -> Option<Cow<'_, str>> {
    error.as_database_error()?.code()
}
