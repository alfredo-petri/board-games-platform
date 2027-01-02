use session_core::testing::contract::digest;
use session_core::testing::fixture_session;
use session_core::{Creation, SessionStore, StoreError};
use session_postgres::testing::{Barrier, TestDatabase, wait_for_locks};

#[derive(Debug)]
struct Race {
    outcomes: [Result<Creation, StoreError>; 2],
    rows: i64,
}

/// Creates two sessions for one reference and releases them once both wait for these locks.
async fn race(database: &TestDatabase, locks: [&str; 2]) -> Race {
    let barrier = Barrier::raise(database).await;
    let mut observer = database.connect().await;
    let store = crate::store(database);
    let attempts = [1, 2].map(|number| {
        let store = store.clone();
        tokio::spawn(async move { store.create(digest('A'), fixture_session(number)).await })
    });

    wait_for_locks(&mut observer, &locks).await;
    barrier.lower().await;

    let [one, other] = attempts;
    Race {
        outcomes: [
            one.await.expect("the first creation finishes"),
            other.await.expect("the second creation finishes"),
        ],
        rows: database.count_sessions().await,
    }
}

/// What S05 requires of a race: one creation, the same session for both and one row.
fn check(race: &Race) -> Result<(), &'static str> {
    use Creation::{Created, Existing};

    let sessions = match &race.outcomes {
        [Ok(Created(created)), Ok(Existing(existing))]
        | [Ok(Existing(existing)), Ok(Created(created))] => (created, existing),
        [Ok(Created(_)), Ok(Created(_))] => return Err("both created a session"),
        _ => return Err("one of them did not return a session"),
    };
    if sessions.0 != sessions.1 {
        return Err("the sessions differ");
    }
    if race.rows != 1 {
        return Err("there is not exactly one row");
    }
    Ok(())
}

#[tokio::test]
async fn s05_simultaneous_connections_create_one_session() {
    let database = TestDatabase::migrated().await;

    let race = race(&database, ["advisory", "transactionid"]).await;

    assert_eq!(check(&race), Ok(()), "{race:?}");
}

#[tokio::test]
async fn s20_without_the_unique_digest_the_same_check_finds_the_duplicate() {
    let mutant = TestDatabase::migrated().await;
    mutant.assert_migrated().await;
    mutant
        .run(
            "ALTER TABLE example_sessions
             DROP CONSTRAINT example_sessions_reference_digest_key",
        )
        .await;

    let duplicated = race(&mutant, ["advisory", "advisory"]).await;

    let verdict = check(&duplicated);
    assert_eq!(verdict, Err("both created a session"), "{duplicated:?}");
    let duplicates = mutant.number(
        "SELECT count(DISTINCT id) FROM example_sessions
         GROUP BY reference_digest HAVING count(*) = 2",
    );
    assert_eq!(duplicates.await, 2);

    let intact = TestDatabase::migrated().await;
    let single = race(&intact, ["advisory", "transactionid"]).await;
    assert_eq!(check(&single), Ok(()), "{single:?}");
}
