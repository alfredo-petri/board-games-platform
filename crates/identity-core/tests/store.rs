use identity_core::testing::contract::entry;
use identity_core::testing::{
    LATER_MS, MemoryVisits, NOW_MS, Rows, StoredInvite, StoredVisit, nickname, secret, seed,
};
use identity_core::{
    Entrance, EntryRequest, Visit, VisitStore, enter_pilot, erase_visit, issue_invite, read_visit,
    rename_visitor, visit_token,
};
use session_core::testing::FixtureSource;

const LIFETIME_MS: i64 = LATER_MS - NOW_MS;

struct Context {
    store: MemoryVisits,
}

async fn setup() -> Context {
    Context {
        store: MemoryVisits::default(),
    }
}

identity_core::identity_store_contract!(setup);

fn request(invite: char, attempt: char) -> EntryRequest {
    EntryRequest {
        invite: secret(invite),
        attempt: secret(attempt),
        nickname: nickname("Bia"),
        current: None,
    }
}

#[tokio::test]
async fn i01_entering_delivers_the_token_of_the_stored_visit() {
    let store = MemoryVisits::default();
    store.put_invite(&StoredInvite::new(1, 'B')).await;
    let source = FixtureSource::default();

    let entrance = enter_pilot(&store, &source, LIFETIME_MS, request('B', 'C')).await;

    let Ok(Entrance::Entered {
        visit,
        token,
        created,
    }) = entrance
    else {
        panic!("expected a visit, got {entrance:?}");
    };
    assert!(created);
    assert_eq!(visit, entry('B', 'C').visit);
    let expected = visit_token(&seed(1), &secret('C'));
    assert_eq!(token.reveal(), expected.reveal());
    assert_eq!(store.read(token.digest(), NOW_MS).await, Ok(Some(visit)));
}

#[tokio::test]
async fn i07_a_repetition_delivers_the_first_token_again() {
    let store = MemoryVisits::default();
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit {
        seed: seed(7),
        ..StoredVisit::new(&invite, 'C', "Bia")
    };
    store.put_both(&invite, &visit).await;
    let source = FixtureSource::default();

    let entrance = enter_pilot(&store, &source, LIFETIME_MS, request('B', 'C')).await;

    let Ok(Entrance::Entered { token, created, .. }) = entrance else {
        panic!("expected a visit, got {entrance:?}");
    };
    assert!(!created);
    assert_eq!(token.reveal(), visit.token().reveal());
}

#[tokio::test]
async fn i10_the_session_of_the_browser_takes_part_in_the_entry() {
    let store = MemoryVisits::default();
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    store.put_invite(&StoredInvite::new(2, 'D')).await;
    let source = FixtureSource::default();
    let request = EntryRequest {
        current: Some(visit.token()),
        ..request('D', 'E')
    };

    let entrance = enter_pilot(&store, &source, LIFETIME_MS, request).await;

    assert!(
        matches!(entrance, Ok(Entrance::VisitActive)),
        "{entrance:?}",
    );
}

#[tokio::test]
async fn i11_the_clock_of_the_source_decides_whether_the_visit_is_active() {
    // The source is fixed at `NOW_MS`.
    let source = FixtureSource::default();
    for (expires_at_ms, active) in [(NOW_MS, false), (NOW_MS + 1, true)] {
        let store = MemoryVisits::default();
        let invite = StoredInvite::new(1, 'B');
        let visit = StoredVisit {
            expires_at_ms,
            ..StoredVisit::new(&invite, 'C', "Bia")
        };
        store.put_both(&invite, &visit).await;
        let token = visit.token();

        let found = read_visit(&store, &source, &token).await;
        assert_eq!(found, Ok(active.then(|| visit.visit())));
        let renamed = rename_visitor(&store, &source, &token, nickname("Lua")).await;
        let expected = active.then(|| Visit {
            nickname: nickname("Lua"),
            expires_at_ms,
        });
        assert_eq!(renamed, Ok(expected));
        let erased = erase_visit(&store, &source, &token).await;
        assert_eq!(erased, Ok(active));
    }
}

#[tokio::test]
async fn i20_issuing_delivers_the_secret_of_the_stored_invite() {
    let store = MemoryVisits::default();
    let source = FixtureSource::default();

    let issued = issue_invite(&store, &source, 1).await;

    let (id, invite) = issued.expect("the invite was issued");
    assert_eq!(id, StoredInvite::new(1, 'B').id);
    assert_eq!(store.invites().await, [id]);
    let request = EntryRequest {
        invite,
        ..request('B', 'C')
    };
    let entrance = enter_pilot(&store, &source, LIFETIME_MS, request).await;
    assert!(
        matches!(entrance, Ok(Entrance::Entered { created: true, .. })),
        "{entrance:?}",
    );
}
