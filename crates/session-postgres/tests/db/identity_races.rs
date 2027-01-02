//! Each race places the first change in a transaction that the test holds open, and confirms it
//! only after the operation under test waits for it.

use identity_core::testing::contract::entry;
use identity_core::testing::{NOW_MS, Rows, StoredInvite, StoredVisit, nickname, seed};
use identity_core::{Entered, Entry, InviteStore, VisitStore, visit_token};
use session_postgres::testing::{TestDatabase, insert_invite, insert_visit, waits_for_the_holder};
use sqlx::postgres::PgConnection;
use tokio::task::JoinSet;

/// Confirms the transaction of the holder once the operation waits for it. Returns the result of
/// the operation and whether it waited.
async fn confirm_during<T: Send + 'static>(
    mut holder: PgConnection,
    database: &TestDatabase,
    operation: impl Future<Output = T> + Send + 'static,
) -> (T, bool) {
    let mut observer = database.connect().await;
    let operation = tokio::spawn(operation);
    let waited = waits_for_the_holder(&mut observer, &operation).await;
    run(&mut holder, "COMMIT").await;
    let result = operation.await.expect("the operation finishes");
    (result, waited)
}

async fn run(connection: &mut PgConnection, sql: &'static str) {
    let executed = sqlx::raw_sql(sql).execute(connection).await;
    executed.expect("run the statements of the test");
}

/// An entry of "Bia" in course: the invite is used and the visit exists, without confirmation.
async fn hold_entry(
    database: &TestDatabase,
    invite: &StoredInvite,
    visit: &StoredVisit,
) -> PgConnection {
    let mut holder = database.connect().await;
    insert_invite(&mut holder, invite).await;
    run(&mut holder, "BEGIN; UPDATE access_invites SET used = true").await;
    insert_visit(&mut holder, visit).await;
    holder
}

#[tokio::test]
async fn i08_a_second_person_waits_and_finds_the_invite_used() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    let holder = hold_entry(&database, &invite, &visit).await;

    let second = store.clone();
    let entering = async move { second.enter(entry('B', 'D')).await };
    let (entered, waited) = confirm_during(holder, &database, entering).await;

    assert_eq!(entered, Ok(Entered::InviteInvalid));
    assert!(waited, "the second entry did not wait for the first one");
    assert_eq!(store.visits().await, [(invite.id, "Bia".to_owned())]);
}

#[tokio::test]
async fn i08_many_people_at_once_start_a_single_visit() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    store.put_invite(&StoredInvite::new(1, 'B')).await;
    let mut entries = JoinSet::new();
    for attempt in 'C'..='J' {
        let store = store.clone();
        entries.spawn(async move { store.enter(entry('B', attempt)).await });
    }

    let results = entries.join_all().await;

    let created = results
        .iter()
        .filter(|result| matches!(result, Ok(Entered::Created(_))));
    assert_eq!(created.count(), 1, "{results:?}");
    let refused = results
        .iter()
        .filter(|result| matches!(result, Ok(Entered::InviteInvalid)));
    assert_eq!(refused.count(), 7, "{results:?}");
    assert_eq!(store.visits().await.len(), 1);
}

#[tokio::test]
async fn i09_a_repetition_waits_and_gets_the_visit_in_course() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    let holder = hold_entry(&database, &invite, &visit).await;

    let second = store.clone();
    let repetition = Entry {
        seed: seed(3),
        token: visit_token(&seed(3), &visit.attempt).digest(),
        ..entry('B', 'C')
    };
    let entering = async move { second.enter(repetition).await };
    let (entered, waited) = confirm_during(holder, &database, entering).await;

    assert_eq!(entered, Ok(Entered::Repeated(visit.visit(), visit.seed)));
    assert!(waited, "the repetition did not wait for the first request");
    let found = store.read(visit.token().digest(), NOW_MS).await;
    assert_eq!(found, Ok(Some(visit.visit())));
}

#[tokio::test]
async fn i12_a_visit_confirmed_during_the_revocation_is_also_revoked() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    let holder = hold_entry(&database, &invite, &visit).await;

    let operator = store.clone();
    let id = invite.id;
    let revoking = async move { operator.revoke(id).await };
    let (revoked, waited) = confirm_during(holder, &database, revoking).await;

    assert_eq!(revoked, Ok(true));
    let found = store.read(visit.token().digest(), NOW_MS).await;
    assert_eq!(found, Ok(None), "the visit survived the revocation");
    assert!(waited, "the revocation did not wait for the entry");
}

#[tokio::test]
async fn i12_an_entry_that_waited_for_the_revocation_is_refused() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    store.put_invite(&StoredInvite::new(1, 'B')).await;
    let mut holder = database.connect().await;
    run(
        &mut holder,
        "BEGIN; UPDATE access_invites SET revoked = true",
    )
    .await;

    let visitor = store.clone();
    let entering = async move { visitor.enter(entry('B', 'C')).await };
    let (entered, waited) = confirm_during(holder, &database, entering).await;

    assert_eq!(entered, Ok(Entered::InviteInvalid));
    assert!(waited, "the entry did not wait for the revocation");
    assert!(store.visits().await.is_empty());
}

#[tokio::test]
async fn i12_a_correction_that_waited_for_the_revocation_writes_nothing() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let mut holder = database.connect().await;
    run(&mut holder, "BEGIN; UPDATE visits SET revoked = true").await;

    let visitor = store.clone();
    let token = visit.token().digest();
    let renaming = async move { visitor.rename(token, nickname("Lua"), NOW_MS).await };
    let (renamed, waited) = confirm_during(holder, &database, renaming).await;

    assert_eq!(renamed, Ok(None));
    assert!(waited, "the correction did not wait for the revocation");
    assert_eq!(store.visits().await, [(invite.id, "Bia".to_owned())]);
}

#[tokio::test]
async fn i12_an_exit_that_waited_for_the_revocation_is_refused() {
    let database = TestDatabase::migrated().await;
    let store = crate::store(&database);
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let mut holder = database.connect().await;
    run(&mut holder, "BEGIN; UPDATE visits SET revoked = true").await;

    let visitor = store.clone();
    let token = visit.token().digest();
    let leaving = async move { visitor.erase(token, NOW_MS).await };
    let (erased, waited) = confirm_during(holder, &database, leaving).await;

    assert_eq!(erased, Ok(false));
    assert!(waited, "the exit did not wait for the revocation");
}
