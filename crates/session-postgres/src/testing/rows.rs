use identity_core::testing::{Rows, StoredInvite, StoredVisit};
use sqlx::PgExecutor;
use sqlx::types::Uuid;

use crate::PostgresStore;
use crate::store::instant;

impl Rows for PostgresStore {
    async fn put_invite(&self, invite: &StoredInvite) {
        insert_invite(&self.pool, invite).await;
    }

    async fn put_visit(&self, visit: &StoredVisit) {
        insert_visit(&self.pool, visit).await;
    }

    async fn invites(&self) -> Vec<Uuid> {
        sqlx::query_scalar("SELECT id FROM access_invites ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .expect("read the invites")
    }

    async fn visits(&self) -> Vec<(Uuid, String)> {
        sqlx::query_as("SELECT invite_id, nickname FROM visits ORDER BY invite_id")
            .fetch_all(&self.pool)
            .await
            .expect("read the visits")
    }
}

/// Inserts an invite outside the adapter, in the transaction of the connection, if any.
pub async fn insert_invite(executor: impl PgExecutor<'_>, invite: &StoredInvite) {
    sqlx::query(
        "INSERT INTO access_invites (id, token_digest, expires_at, used, revoked)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(invite.id)
    .bind(invite.secret.digest().as_bytes().as_slice())
    .bind(instant(invite.expires_at_ms).expect("a valid instant"))
    .bind(invite.used)
    .bind(invite.revoked)
    .execute(executor)
    .await
    .expect("place an invite");
}

/// Inserts a visit outside the adapter, in the transaction of the connection, if any.
pub async fn insert_visit(executor: impl PgExecutor<'_>, visit: &StoredVisit) {
    sqlx::query(
        "INSERT INTO visits
            (invite_id, attempt_digest, token_seed, token_digest, nickname, expires_at, revoked)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(visit.invite)
    .bind(visit.attempt.digest().as_bytes().as_slice())
    .bind(visit.seed.as_bytes().as_slice())
    .bind(visit.token().digest().as_bytes().as_slice())
    .bind(visit.nickname.as_str())
    .bind(instant(visit.expires_at_ms).expect("a valid instant"))
    .bind(visit.revoked)
    .execute(executor)
    .await
    .expect("place a visit");
}
