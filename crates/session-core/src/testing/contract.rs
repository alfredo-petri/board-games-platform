//! What every storage adapter must do. Each check receives its own empty and prepared store.

use crate::testing::fixture_session;
use crate::{
    Creation, PawnColor, Reference, ReferenceDigest, Session, SessionStore, State, StoreError,
};

/// Declares one test per check. `$setup` is an async function that returns a value with the store
/// in its field `store`.
#[macro_export]
macro_rules! session_store_contract {
    ($setup:ident) => {
        $crate::session_store_contract!($setup:
            s01_a_new_reference_stores_the_given_session,
            s02_reading_returns_every_field_unchanged,
            s05_a_repeated_reference_returns_the_first_session,
            s05_simultaneous_creations_agree_on_one_session,
            s11_a_prepared_store_is_ready,
            s14_an_unknown_reference_has_no_session,
            s19_a_colliding_id_is_not_confirmed,
        );
    };
    ($setup:ident: $($check:ident),+ $(,)?) => {
        $(
            #[tokio::test]
            async fn $check() {
                let context = $setup().await;
                $crate::testing::contract::$check(&context.store).await;
            }
        )+
    };
}

/// The digest of a valid reference that starts with the letter, from `A` to `Z`.
pub fn digest(letter: char) -> ReferenceDigest {
    let text = format!("{letter}{}", "A".repeat(42));
    let reference: Reference = text.parse().expect("a valid reference");
    reference.digest()
}

pub async fn s01_a_new_reference_stores_the_given_session(store: &impl SessionStore) {
    let session = fixture_session(1);

    let creation = store.create(digest('A'), session.clone()).await;

    assert_eq!(creation, Ok(Creation::Created(session.clone())));
    assert_eq!(store.find(digest('A')).await, Ok(Some(session)));
}

pub async fn s02_reading_returns_every_field_unchanged(store: &impl SessionStore) {
    let sessions = [
        ('A', "Brisa 1", PawnColor::Blue, 1, 0),
        ('B', "Farol 50", PawnColor::Green, 10, 1_798_804_800_007),
        ('C', "Nuvem 99", PawnColor::Red, 20, 1_830_297_599_999),
    ];
    let mut number = 0;
    let sessions = sessions.map(|(letter, name, pawn_color, square, created_at_ms)| {
        number += 1;
        let session = Session {
            name: name.to_owned(),
            state: State { pawn_color, square },
            created_at_ms,
            ..fixture_session(number)
        };
        (digest(letter), session)
    });

    for (digest, session) in &sessions {
        let creation = store.create(*digest, session.clone()).await;
        assert_eq!(creation, Ok(Creation::Created(session.clone())));
    }
    for _ in 0..2 {
        for (digest, session) in &sessions {
            assert_eq!(store.find(*digest).await, Ok(Some(session.clone())));
        }
    }
}

pub async fn s05_a_repeated_reference_returns_the_first_session(store: &impl SessionStore) {
    let first = fixture_session(1);
    let other = Session {
        name: "Farol 7".to_owned(),
        created_at_ms: 0,
        ..fixture_session(2)
    };

    let creation = store.create(digest('A'), first.clone()).await;
    let repetition = store.create(digest('A'), other).await;

    assert_eq!(creation, Ok(Creation::Created(first.clone())));
    assert_eq!(repetition, Ok(Creation::Existing(first.clone())));
    assert_eq!(store.find(digest('A')).await, Ok(Some(first)));
}

pub async fn s05_simultaneous_creations_agree_on_one_session(store: &impl SessionStore) {
    let (one, other) = tokio::join!(
        store.create(digest('A'), fixture_session(1)),
        store.create(digest('A'), fixture_session(2)),
    );

    let (created, existing) = match (one, other) {
        (Ok(Creation::Created(created)), Ok(Creation::Existing(existing)))
        | (Ok(Creation::Existing(existing)), Ok(Creation::Created(created))) => (created, existing),
        outcomes => panic!("expected one created and one existing session, got {outcomes:?}"),
    };
    assert_eq!(created, existing);
    assert_eq!(store.find(digest('A')).await, Ok(Some(created)));
}

pub async fn s11_a_prepared_store_is_ready(store: &impl SessionStore) {
    assert_eq!(store.ready().await, Ok(()));
}

pub async fn s14_an_unknown_reference_has_no_session(store: &impl SessionStore) {
    let session = fixture_session(1);

    let creation = store.create(digest('A'), session.clone()).await;

    assert_eq!(creation, Ok(Creation::Created(session.clone())));
    assert_eq!(store.find(digest('B')).await, Ok(None));
    assert_eq!(store.find(digest('A')).await, Ok(Some(session)));
}

pub async fn s19_a_colliding_id_is_not_confirmed(store: &impl SessionStore) {
    let session = fixture_session(1);
    let colliding = Session {
        name: "Nuvem 3".to_owned(),
        ..fixture_session(1)
    };
    let repeated = fixture_session(2);

    let creation = store.create(digest('A'), session.clone()).await;
    let collision = store.create(digest('B'), colliding).await;

    assert_eq!(creation, Ok(Creation::Created(session.clone())));
    assert_eq!(collision, Err(StoreError::Unconfirmed));
    assert_eq!(store.find(digest('B')).await, Ok(None));
    assert_eq!(store.find(digest('A')).await, Ok(Some(session)));

    let repetition = store.create(digest('B'), repeated.clone()).await;
    assert_eq!(repetition, Ok(Creation::Created(repeated)));
}
