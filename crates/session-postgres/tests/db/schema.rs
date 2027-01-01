use session_core::testing::contract::digest;
use session_core::testing::fixture_session;
use session_core::{Creation, Reference, SessionStore};
use session_postgres::testing::{TestDatabase, insert_session};

/// Encodes the bytes from 0 to 31.
const REFERENCE: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
const REFERENCE_BYTES: &str = "000102030405060708090a0b0c0d0e0f";
const DIGEST: &str = "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd";

#[tokio::test]
async fn s01_the_row_keeps_every_field_and_only_the_digest_of_the_reference() {
    let database = TestDatabase::migrated().await;
    let reference: Reference = REFERENCE.parse().expect("a valid reference");

    let store = crate::store(&database);
    let creation = store.create(reference.digest(), fixture_session(1)).await;

    assert_eq!(creation, Ok(Creation::Created(fixture_session(1))));
    assert_eq!(database.count_sessions().await, 1);
    let stored = database
        .text(
            "SELECT concat_ws(' | ', id, encode(reference_digest, 'hex'), name,
                state = '{\"pawnColor\": \"blue\", \"square\": 7}'::jsonb, format_version,
                to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS.US'))
             FROM example_sessions",
        )
        .await;
    let expected = [
        "00000000-0000-4000-8000-000000000001",
        DIGEST,
        "Brisa 42",
        "t",
        "1",
        "2027-01-01 12:00:00.123000",
    ];
    assert_eq!(stored, expected.join(" | "));
    let row = database
        .text("SELECT entry::text FROM example_sessions entry")
        .await;
    assert!(!row.contains(REFERENCE), "the reference was stored");
    assert!(!row.contains(REFERENCE_BYTES), "its bytes were stored");
}

#[tokio::test]
async fn s01_the_columns_have_the_specified_types_and_are_required() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;

    let columns = database
        .text(
            "SELECT string_agg(
                concat_ws(' ', attname, format_type(atttypid, atttypmod), attnotnull),
                ', ' ORDER BY attname)
             FROM pg_attribute
             WHERE attrelid = 'example_sessions'::regclass
                AND attname IN ('id', 'reference_digest', 'state', 'created_at')",
        )
        .await;

    let expected = [
        "created_at timestamp(3) with time zone t",
        "id uuid t",
        "reference_digest bytea t",
        "state jsonb t",
    ];
    assert_eq!(columns, expected.join(", "));
}

#[tokio::test]
async fn s01_the_digest_has_32_bytes_and_is_unique() {
    let database = TestDatabase::migrated().await;
    database.assert_migrated().await;
    let mut connection = database.connect().await;
    let valid = digest('A');
    let valid = valid.as_bytes().as_slice();

    let inserted = insert_session(&mut connection, valid, &fixture_session(1)).await;
    assert!(inserted.is_ok(), "{inserted:?}");

    for length in [0, 31, 33] {
        let other = vec![7; length];
        let inserted = insert_session(&mut connection, &other, &fixture_session(2)).await;
        let error = inserted.expect_err("the length of the digest was accepted");
        let error = error.into_database_error().expect("a database error");
        assert!(error.is_check_violation(), "{length} bytes: {error}");
    }

    let inserted = insert_session(&mut connection, valid, &fixture_session(2)).await;
    let error = inserted.expect_err("the repeated digest was accepted");
    let error = error.into_database_error().expect("a database error");
    assert_eq!(
        error.constraint(),
        Some("example_sessions_reference_digest_key"),
    );
    assert_eq!(database.count_sessions().await, 1);
}
