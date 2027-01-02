use identity_core::{
    Entered, Entry, Invite, InviteStore, Nickname, Purged, SecretDigest, Seed, Visit, VisitStore,
};
use session_core::StoreError;
use sqlx::Connection;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgConnection;
use sqlx::types::Uuid;
use sqlx::types::time::OffsetDateTime;

use crate::PostgresStore;
use crate::lease::Lease;
use crate::store::{check_history, failure, instant, milliseconds, unconfirmed};

/// Each write is a single statement, so that an interruption never leaves half of it.
impl VisitStore for PostgresStore {
    async fn enter(&self, entry: Entry) -> Result<Entered, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let entered = enter(lease.connection(), &self.expected, entry).await;
        lease.release();
        entered
    }

    async fn read(&self, token: SecretDigest, now_ms: i64) -> Result<Option<Visit>, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let visit = read(lease.connection(), &self.expected, token, now_ms).await;
        lease.release();
        visit
    }

    async fn rename(
        &self,
        token: SecretDigest,
        nickname: Nickname,
        now_ms: i64,
    ) -> Result<Option<Visit>, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let connection = lease.connection();
        let visit = rename(connection, &self.expected, token, &nickname, now_ms).await;
        lease.release();
        visit
    }

    async fn erase(&self, token: SecretDigest, now_ms: i64) -> Result<bool, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let erased = erase(lease.connection(), &self.expected, token, now_ms).await;
        lease.release();
        erased
    }
}

impl InviteStore for PostgresStore {
    async fn issue(&self, invite: Invite) -> Result<(), StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let issued = issue(lease.connection(), &self.expected, invite).await;
        lease.release();
        issued
    }

    async fn revoke(&self, id: Uuid) -> Result<bool, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let revoked = revoke(lease.connection(), &self.expected, id).await;
        lease.release();
        revoked
    }

    async fn purge(&self, now_ms: i64) -> Result<Purged, StoreError> {
        let mut lease = Lease::acquire(&self.pool).await?;
        let purged = purge(lease.connection(), &self.expected, now_ms).await;
        lease.release();
        purged
    }
}

async fn enter(
    connection: &mut PgConnection,
    expected: &Migrator,
    entry: Entry,
) -> Result<Entered, StoreError> {
    check_history(connection, expected).await?;
    let now = instant(entry.now_ms)?;
    let current = entry.current.as_ref();
    // Another use of the invite waits here for this one, and then finds it used.
    let stored: Option<VisitRow> = sqlx::query_as(
        "WITH invite AS (
            UPDATE access_invites SET used = true
            WHERE token_digest = $1 AND NOT used AND NOT revoked AND expires_at > $2
                AND NOT EXISTS (
                    SELECT FROM visits
                    WHERE token_digest = $3 AND NOT revoked AND expires_at > $2
                )
            RETURNING id
         )
         INSERT INTO visits
            (invite_id, attempt_digest, token_seed, token_digest, nickname, expires_at)
         SELECT id, $4, $5, $6, $7, $8 FROM invite
         RETURNING nickname, expires_at",
    )
    .bind(entry.invite.as_bytes().as_slice())
    .bind(now)
    .bind(current.map(|token| token.as_bytes().as_slice()))
    .bind(entry.attempt.as_bytes().as_slice())
    .bind(entry.seed.as_bytes().as_slice())
    .bind(entry.token.as_bytes().as_slice())
    .bind(entry.visit.nickname.as_str())
    .bind(instant(entry.visit.expires_at_ms)?)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| unconfirmed(&error))?;
    match stored {
        Some(row) => Ok(Entered::Created(to_visit(row)?)),
        None => explain(connection, &entry, now).await,
    }
}

/// Finds out why the invite was not used. Only a new statement sees what was confirmed while the
/// entry waited.
async fn explain(
    connection: &mut PgConnection,
    entry: &Entry,
    now: OffsetDateTime,
) -> Result<Entered, StoreError> {
    let repeated: Option<(String, OffsetDateTime, [u8; 32])> = sqlx::query_as(
        "SELECT visit.nickname, visit.expires_at, visit.token_seed
         FROM visits visit JOIN access_invites invite ON invite.id = visit.invite_id
         WHERE invite.token_digest = $1 AND visit.attempt_digest = $2
            AND NOT visit.revoked AND visit.expires_at > $3",
    )
    .bind(entry.invite.as_bytes().as_slice())
    .bind(entry.attempt.as_bytes().as_slice())
    .bind(now)
    .fetch_optional(&mut *connection)
    .await
    .map_err(|error| failure(&error))?;
    if let Some((nickname, expires_at, seed)) = repeated {
        let visit = to_visit((nickname, expires_at))?;
        return Ok(Entered::Repeated(visit, Seed::from_bytes(seed)));
    }
    let expires_at: Option<OffsetDateTime> = sqlx::query_scalar(
        "SELECT expires_at FROM access_invites
         WHERE token_digest = $1 AND NOT used AND NOT revoked",
    )
    .bind(entry.invite.as_bytes().as_slice())
    .fetch_optional(connection)
    .await
    .map_err(|error| failure(&error))?;
    Ok(match expires_at {
        None => Entered::InviteInvalid,
        Some(expires_at) if expires_at <= now => Entered::InviteExpired,
        // The invite works, so only the visit of the browser was in the way.
        Some(_) => Entered::VisitActive,
    })
}

async fn read(
    connection: &mut PgConnection,
    expected: &Migrator,
    token: SecretDigest,
    now_ms: i64,
) -> Result<Option<Visit>, StoreError> {
    check_history(connection, expected).await?;
    let row: Option<VisitRow> = sqlx::query_as(
        "SELECT nickname, expires_at FROM visits
         WHERE token_digest = $1 AND NOT revoked AND expires_at > $2",
    )
    .bind(token.as_bytes().as_slice())
    .bind(instant(now_ms)?)
    .fetch_optional(connection)
    .await
    .map_err(|error| failure(&error))?;
    row.map(to_visit).transpose()
}

async fn rename(
    connection: &mut PgConnection,
    expected: &Migrator,
    token: SecretDigest,
    nickname: &Nickname,
    now_ms: i64,
) -> Result<Option<Visit>, StoreError> {
    check_history(connection, expected).await?;
    let row: Option<VisitRow> = sqlx::query_as(
        "UPDATE visits SET nickname = $3
         WHERE token_digest = $1 AND NOT revoked AND expires_at > $2
         RETURNING nickname, expires_at",
    )
    .bind(token.as_bytes().as_slice())
    .bind(instant(now_ms)?)
    .bind(nickname.as_str())
    .fetch_optional(connection)
    .await
    .map_err(|error| unconfirmed(&error))?;
    row.map(to_visit).transpose()
}

async fn erase(
    connection: &mut PgConnection,
    expected: &Migrator,
    token: SecretDigest,
    now_ms: i64,
) -> Result<bool, StoreError> {
    check_history(connection, expected).await?;
    let erased = sqlx::query(
        "DELETE FROM visits
         WHERE token_digest = $1 AND NOT revoked AND expires_at > $2",
    )
    .bind(token.as_bytes().as_slice())
    .bind(instant(now_ms)?)
    .execute(connection)
    .await
    .map_err(|error| unconfirmed(&error))?;
    Ok(erased.rows_affected() > 0)
}

async fn issue(
    connection: &mut PgConnection,
    expected: &Migrator,
    invite: Invite,
) -> Result<(), StoreError> {
    check_history(connection, expected).await?;
    sqlx::query("INSERT INTO access_invites (id, token_digest, expires_at) VALUES ($1, $2, $3)")
        .bind(invite.id)
        .bind(invite.digest.as_bytes().as_slice())
        .bind(instant(invite.expires_at_ms)?)
        .execute(connection)
        .await
        .map_err(|error| unconfirmed(&error))?;
    Ok(())
}

async fn revoke(
    connection: &mut PgConnection,
    expected: &Migrator,
    id: Uuid,
) -> Result<bool, StoreError> {
    check_history(connection, expected).await?;
    let transaction = connection.begin().await;
    let mut transaction = transaction.map_err(|error| failure(&error))?;
    // This waits for an entry in course, and prevents any later one.
    let invites = sqlx::query("UPDATE access_invites SET revoked = true WHERE id = $1")
        .bind(id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| unconfirmed(&error))?;
    // Only a new statement sees the visit confirmed during that wait.
    sqlx::query("UPDATE visits SET revoked = true WHERE invite_id = $1")
        .bind(id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| unconfirmed(&error))?;
    let committed = transaction.commit().await;
    committed.map_err(|error| unconfirmed(&error))?;
    Ok(invites.rows_affected() > 0)
}

async fn purge(
    connection: &mut PgConnection,
    expected: &Migrator,
    now_ms: i64,
) -> Result<Purged, StoreError> {
    check_history(connection, expected).await?;
    let now = instant(now_ms)?;
    let visits = sqlx::query("DELETE FROM visits WHERE revoked OR expires_at <= $1")
        .bind(now)
        .execute(&mut *connection)
        .await
        .map_err(|error| unconfirmed(&error))?;
    let invites = sqlx::query(
        "DELETE FROM access_invites invite
         WHERE (used OR revoked OR expires_at <= $1)
            AND NOT EXISTS (SELECT FROM visits WHERE invite_id = invite.id)",
    )
    .bind(now)
    .execute(connection)
    .await
    .map_err(|error| unconfirmed(&error))?;
    Ok(Purged {
        visits: visits.rows_affected(),
        invites: invites.rows_affected(),
    })
}

/// The nickname and the end of the visit.
type VisitRow = (String, OffsetDateTime);

fn to_visit((nickname, expires_at): VisitRow) -> Result<Visit, StoreError> {
    Ok(Visit {
        nickname: nickname.parse().map_err(|_| StoreError::Internal)?,
        expires_at_ms: milliseconds(expires_at),
    })
}
