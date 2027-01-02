use sqlx::Connection;
use sqlx::postgres::PgConnection;

use crate::testing::TestDatabase;

/// Holds every insertion after its row and index entries exist, before its confirmation.
///
/// Each insertion waits for an advisory lock that this value takes first.
pub struct Barrier {
    holder: PgConnection,
}

impl Barrier {
    pub async fn raise(database: &TestDatabase) -> Self {
        database.assert_migrated().await;
        let mut holder = database.connect().await;
        sqlx::raw_sql(
            "SELECT pg_advisory_lock(7005);
             CREATE FUNCTION hold_insertion() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 PERFORM pg_advisory_xact_lock(7005);
                 RETURN NULL;
             END
             $$;
             CREATE TRIGGER hold_insertion AFTER INSERT ON example_sessions
                 FOR EACH ROW EXECUTE FUNCTION hold_insertion();",
        )
        .execute(&mut holder)
        .await
        .expect("raise the barrier");
        Self { holder }
    }

    /// Lets every insertion finish, including the ones still to come.
    pub async fn lower(self) {
        self.holder.close().await.expect("lower the barrier");
    }
}
