use std::time::Duration;

use identity_core::testing::contract::entry;
use identity_core::testing::{LATER_MS, NOW_MS, Rows, StoredInvite, StoredVisit, nickname};
use identity_core::{Entered, InviteStore, VisitStore};
use session_core::{Cause, StoreError};
use session_postgres::testing::TestDatabase;
use session_postgres::{Limits, PostgresStore, migrator};

struct Context {
    store: PostgresStore,
    _database: TestDatabase,
}

async fn setup() -> Context {
    let database = TestDatabase::migrated().await;
    Context {
        store: crate::store(&database),
        _database: database,
    }
}

identity_core::identity_store_contract!(setup);

const SECRETS: &str = "SELECT concat(
    (SELECT string_agg(invite::text, ' ') FROM access_invites invite),
    (SELECT string_agg(visit::text, ' ') FROM visits visit))";

/// The SHA-256 of the secrets of the letters, calculated outside this project.
const INVITE_DIGEST: &str = "4b78063b9c224da311bd1d3fb969bba19e7e91ee07b506f9c4c438828915563f";
const ATTEMPT_DIGEST: &str = "067dc6a810183e9069f63c2020b692c122c8d58263ed7f5c0e531504dc3b6e06";

#[tokio::test]
async fn i01_the_storage_has_the_digests_and_none_of_the_secrets() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    store.put_invite(&invite).await;

    let entered = store.enter(entry('B', 'C')).await;

    assert!(matches!(entered, Ok(Entered::Created(_))), "{entered:?}");
    let rows = database.text(SECRETS).await;
    for digest in [INVITE_DIGEST, ATTEMPT_DIGEST] {
        assert!(rows.contains(digest), "{rows}");
    }
    let token = StoredVisit::new(&invite, 'C', "Bia").token();
    // Each secret starts with these bytes, or has this text.
    for secret in ["04000000", "08000000", "BAAAA", "CAAAA", &token.reveal()] {
        assert!(!rows.contains(secret), "{secret} is in {rows}");
    }
}

#[tokio::test]
async fn i01_the_columns_are_only_the_ones_of_the_data_map() {
    let database = TestDatabase::migrated().await;

    let columns = database
        .text(
            "SELECT string_agg(
                concat_ws(' ', attrelid::regclass, attname,
                    format_type(atttypid, atttypmod), attnotnull),
                ', ' ORDER BY attrelid::regclass::text, attname)
             FROM pg_attribute
             WHERE attrelid IN ('access_invites'::regclass, 'visits'::regclass)
                AND attnum > 0 AND NOT attisdropped",
        )
        .await;

    let expected = [
        "access_invites expires_at timestamp(3) with time zone t",
        "access_invites id uuid t",
        "access_invites revoked boolean t",
        "access_invites token_digest bytea t",
        "access_invites used boolean t",
        "visits attempt_digest bytea t",
        "visits expires_at timestamp(3) with time zone t",
        "visits invite_id uuid t",
        "visits nickname text t",
        "visits revoked boolean t",
        "visits token_digest bytea t",
        "visits token_seed bytea t",
    ];
    assert_eq!(columns, expected.join(", "));
}

#[tokio::test]
async fn i22_a_blocked_statement_ends_at_its_own_limit() {
    let database = TestDatabase::migrated().await;
    let limits = Limits {
        statement_timeout: Duration::from_millis(300),
        ..crate::LIMITS
    };
    let store = PostgresStore::new(database.options(), limits, migrator());
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let mut blocker = database.connect().await;
    sqlx::raw_sql("BEGIN; LOCK TABLE access_invites, visits IN ACCESS EXCLUSIVE MODE")
        .execute(&mut blocker)
        .await
        .expect("lock the tables");
    let token = visit.token().digest();
    let blocked = StoreError::Unavailable(Cause::Statement);

    assert_eq!(store.enter(entry('B', 'C')).await, Err(blocked));
    assert_eq!(store.read(token, NOW_MS).await, Err(blocked));
    let renamed = store.rename(token, nickname("Lua"), NOW_MS).await;
    assert_eq!(renamed, Err(blocked));
    assert_eq!(store.erase(token, NOW_MS).await, Err(blocked));
    assert_eq!(store.revoke(invite.id).await, Err(blocked));
    assert_eq!(store.purge(LATER_MS).await, Err(blocked));

    sqlx::raw_sql("ROLLBACK")
        .execute(&mut blocker)
        .await
        .expect("release the tables");
    assert_eq!(store.read(token, NOW_MS).await, Ok(Some(visit.visit())));
}

#[tokio::test]
async fn i22_nothing_works_before_the_migration() {
    let database = TestDatabase::create().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    let token = invite.secret.digest();
    let refused = StoreError::Unavailable(Cause::Migration);

    assert_eq!(store.enter(entry('B', 'C')).await, Err(refused));
    assert_eq!(store.read(token, NOW_MS).await, Err(refused));
    let renamed = store.rename(token, nickname("Lua"), NOW_MS).await;
    assert_eq!(renamed, Err(refused));
    assert_eq!(store.erase(token, NOW_MS).await, Err(refused));
    assert_eq!(store.revoke(invite.id).await, Err(refused));
    assert_eq!(store.purge(NOW_MS).await, Err(refused));
    assert!(!database.has_table("visits").await);
}
