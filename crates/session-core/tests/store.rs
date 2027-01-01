use std::sync::Arc;

use session_core::testing::contract::digest;
use session_core::testing::{FixtureSource, MemoryStore, fixture_session};
use session_core::{Creation, Reference, SessionStore, create_session, find_session};

struct Context {
    store: MemoryStore,
}

async fn setup() -> Context {
    Context {
        store: MemoryStore::default(),
    }
}

session_core::session_store_contract!(setup);

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn s05_parallel_creations_store_a_single_session() {
    let store = Arc::new(MemoryStore::default());
    let attempts: Vec<_> = (1..=16)
        .map(|number| {
            let store = Arc::clone(&store);
            tokio::spawn(async move { store.create(digest('A'), fixture_session(number)).await })
        })
        .collect();

    let mut created = Vec::new();
    let mut existing = Vec::new();
    for attempt in attempts {
        match attempt.await.expect("the attempt finishes") {
            Ok(Creation::Created(session)) => created.push(session),
            Ok(Creation::Existing(session)) => existing.push(session),
            Err(error) => panic!("expected a session, got {error:?}"),
        }
    }

    assert_eq!(created.len(), 1);
    assert_eq!(existing, vec![created[0].clone(); 15]);
}

#[tokio::test]
async fn s01_creating_stores_the_drawn_session_under_the_digest() {
    let store = MemoryStore::default();
    let source = FixtureSource::default();
    let reference: Reference = "A".repeat(43).parse().expect("a valid reference");

    let creation = create_session(&store, &source, &reference).await;

    assert_eq!(creation, Ok(Creation::Created(fixture_session(1))));
    let stored = store.find(reference.digest()).await;
    assert_eq!(stored, Ok(Some(fixture_session(1))));
}

#[tokio::test]
async fn s02_finding_returns_the_first_session_of_the_reference() {
    let store = MemoryStore::default();
    let source = FixtureSource::default();
    let reference: Reference = "A".repeat(43).parse().expect("a valid reference");

    let creation = create_session(&store, &source, &reference).await;
    let repetition = create_session(&store, &source, &reference).await;

    assert_eq!(creation, Ok(Creation::Created(fixture_session(1))));
    assert_eq!(repetition, Ok(Creation::Existing(fixture_session(1))));
    let found = find_session(&store, &reference).await;
    assert_eq!(found, Ok(Some(fixture_session(1))));
}
