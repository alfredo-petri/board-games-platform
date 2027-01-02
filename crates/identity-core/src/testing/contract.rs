//! What every storage adapter must do. Each check receives its own empty store, places the rows it
//! needs directly and first verifies its own rule.

use uuid::Uuid;

use crate::testing::{LATER_MS, NOW_MS, Rows, StoredInvite, StoredVisit, nickname, secret, seed};
use crate::{
    Entered, Entry, Invite, InviteStore, Purged, SecretDigest, Visit, VisitStore, visit_token,
};

/// Everything that an adapter offers to this suite.
pub trait Adapter: VisitStore + InviteStore + Rows {}

impl<T: VisitStore + InviteStore + Rows> Adapter for T {}

/// Declares one test per check. `$setup` is an async function that returns a value with the store
/// in its field `store`.
#[macro_export]
macro_rules! identity_store_contract {
    ($setup:ident) => {
        $crate::identity_store_contract!($setup:
            i01_a_valid_invite_starts_the_given_visit,
            i02_reading_returns_the_visit_and_changes_nothing,
            i03_renaming_changes_only_the_nickname,
            i04_erasing_leaves_no_visit_and_does_not_reopen_the_invite,
            i05_an_invite_ends_at_its_exact_instant,
            i06_unknown_used_and_revoked_invites_are_equally_invalid,
            i07_the_same_attempt_returns_the_same_visit_and_seed,
            i07_another_attempt_gets_nothing_from_a_used_invite,
            i07_an_attempt_does_not_revive_a_visit_that_ended,
            i10_an_active_visit_keeps_the_new_invite_unused,
            i10_a_visit_that_ended_does_not_prevent_an_entry,
            i10_the_invite_is_checked_before_the_visit_of_the_browser,
            i11_a_visit_ends_at_its_exact_instant,
            i12_revoking_an_invite_also_ends_its_visit,
            i12_revoking_an_unused_invite_prevents_the_entry,
            i12_only_an_existing_invite_can_be_revoked,
            i13_a_revoked_visit_is_neither_read_nor_changed,
            i14_each_token_reaches_only_its_own_visit,
            i20_an_issued_invite_can_be_used,
            i20_purging_keeps_only_what_still_works,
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

/// An entry as "Bia", at `NOW_MS`, until `LATER_MS`.
pub fn entry(invite: char, attempt: char) -> Entry {
    Entry {
        invite: secret(invite).digest(),
        attempt: secret(attempt).digest(),
        seed: seed(1),
        token: visit_token(&seed(1), &secret(attempt)).digest(),
        visit: Visit {
            nickname: nickname("Bia"),
            expires_at_ms: LATER_MS,
        },
        current: None,
        now_ms: NOW_MS,
    }
}

fn token(visit: &StoredVisit) -> SecretDigest {
    visit.token().digest()
}

fn named(invite: &StoredInvite, name: &str) -> (Uuid, String) {
    (invite.id, name.to_owned())
}

pub async fn i01_a_valid_invite_starts_the_given_visit(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    store.put_invite(&invite).await;
    let entry = entry('B', 'C');

    let entered = store.enter(entry.clone()).await;

    assert_eq!(entered, Ok(Entered::Created(entry.visit.clone())));
    assert_eq!(store.visits().await, [named(&invite, "Bia")]);
    let found = store.read(entry.token, NOW_MS).await;
    assert_eq!(found, Ok(Some(entry.visit)));
}

pub async fn i02_reading_returns_the_visit_and_changes_nothing(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;

    for now_ms in [NOW_MS, NOW_MS + 1000, NOW_MS] {
        let found = store.read(token(&visit), now_ms).await;
        assert_eq!(found, Ok(Some(visit.visit())));
    }

    let unknown = store.read(secret('Z').digest(), NOW_MS).await;
    assert_eq!(unknown, Ok(None));
}

pub async fn i03_renaming_changes_only_the_nickname(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let expected = Visit {
        nickname: nickname("Bia Lua"),
        expires_at_ms: LATER_MS,
    };

    let now_ms = NOW_MS + 1000;
    let renamed = store.rename(token(&visit), nickname("Bia Lua"), now_ms);

    assert_eq!(renamed.await, Ok(Some(expected.clone())));
    assert_eq!(store.read(token(&visit), NOW_MS).await, Ok(Some(expected)));
}

pub async fn i04_erasing_leaves_no_visit_and_does_not_reopen_the_invite(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;

    let erased = store.erase(token(&visit), NOW_MS).await;

    assert_eq!(erased, Ok(true));
    assert!(store.visits().await.is_empty());
    assert_eq!(store.read(token(&visit), NOW_MS).await, Ok(None));
    assert_eq!(store.erase(token(&visit), NOW_MS).await, Ok(false));
    for attempt in ['C', 'D'] {
        let entered = store.enter(entry('B', attempt)).await;
        assert_eq!(entered, Ok(Entered::InviteInvalid), "{attempt}");
    }
}

pub async fn i05_an_invite_ends_at_its_exact_instant(store: &impl Adapter) {
    let ended = StoredInvite {
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(1, 'B')
    };
    let ending = StoredInvite {
        expires_at_ms: NOW_MS + 1,
        ..StoredInvite::new(2, 'D')
    };
    store.put_invite(&ended).await;
    store.put_invite(&ending).await;

    let late = store.enter(entry('B', 'C')).await;
    let in_time = store.enter(entry('D', 'E')).await;

    assert_eq!(late, Ok(Entered::InviteExpired));
    assert!(matches!(in_time, Ok(Entered::Created(_))), "{in_time:?}");
    assert_eq!(store.visits().await, [named(&ending, "Bia")]);
}

pub async fn i06_unknown_used_and_revoked_invites_are_equally_invalid(store: &impl Adapter) {
    let used = StoredInvite {
        used: true,
        ..StoredInvite::new(1, 'B')
    };
    let revoked = StoredInvite {
        revoked: true,
        ..StoredInvite::new(2, 'D')
    };
    // Having also expired must not tell them apart.
    let used_and_expired = StoredInvite {
        used: true,
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(3, 'E')
    };
    let revoked_and_expired = StoredInvite {
        revoked: true,
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(4, 'F')
    };
    for invite in [used, revoked, used_and_expired, revoked_and_expired] {
        store.put_invite(&invite).await;
    }

    for invite in ['B', 'D', 'E', 'F', 'Z'] {
        let entered = store.enter(entry(invite, 'C')).await;
        assert_eq!(entered, Ok(Entered::InviteInvalid), "{invite}");
    }
    assert!(store.visits().await.is_empty());
}

pub async fn i07_the_same_attempt_returns_the_same_visit_and_seed(store: &impl Adapter) {
    // The invite may end while its visit goes on.
    let invite = StoredInvite {
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(1, 'B')
    };
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let repetition = Entry {
        seed: seed(3),
        token: visit_token(&seed(3), &secret('C')).digest(),
        visit: Visit {
            nickname: nickname("Outra"),
            expires_at_ms: LATER_MS + 1000,
        },
        // The browser may have received the cookie without the rest of the response.
        current: Some(token(&visit)),
        ..entry('B', 'C')
    };

    let entered = store.enter(repetition).await;

    assert_eq!(entered, Ok(Entered::Repeated(visit.visit(), visit.seed)));
    let found = store.read(token(&visit), NOW_MS).await;
    assert_eq!(found, Ok(Some(visit.visit())));
    assert_eq!(store.visits().await, [named(&invite, "Bia")]);
}

pub async fn i07_another_attempt_gets_nothing_from_a_used_invite(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;

    let entered = store.enter(entry('B', 'D')).await;

    assert_eq!(entered, Ok(Entered::InviteInvalid));
    assert_eq!(store.visits().await, [named(&invite, "Bia")]);
}

pub async fn i07_an_attempt_does_not_revive_a_visit_that_ended(store: &impl Adapter) {
    let first = StoredInvite::new(1, 'B');
    let expired = StoredVisit {
        expires_at_ms: NOW_MS,
        ..StoredVisit::new(&first, 'C', "Bia")
    };
    let second = StoredInvite::new(2, 'D');
    let revoked = StoredVisit {
        revoked: true,
        ..StoredVisit::new(&second, 'E', "Caio")
    };
    store.put_both(&first, &expired).await;
    store.put_both(&second, &revoked).await;

    for (invite, attempt) in [('B', 'C'), ('D', 'E')] {
        let entered = store.enter(entry(invite, attempt)).await;
        assert_eq!(entered, Ok(Entered::InviteInvalid), "{invite}");
    }
}

pub async fn i10_an_active_visit_keeps_the_new_invite_unused(store: &impl Adapter) {
    let first = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&first, 'C', "Bia");
    store.put_both(&first, &visit).await;
    store.put_invite(&StoredInvite::new(2, 'D')).await;
    let second = Entry {
        current: Some(token(&visit)),
        ..entry('D', 'E')
    };

    let entered = store.enter(second.clone()).await;

    assert_eq!(entered, Ok(Entered::VisitActive));
    assert_eq!(store.visits().await, [named(&first, "Bia")]);
    // Another browser proves that the invite still works.
    let elsewhere = Entry {
        current: None,
        ..second
    };
    let entered = store.enter(elsewhere).await;
    assert!(matches!(entered, Ok(Entered::Created(_))), "{entered:?}");
}

pub async fn i10_a_visit_that_ended_does_not_prevent_an_entry(store: &impl Adapter) {
    let first = StoredInvite::new(1, 'B');
    let expired = StoredVisit {
        expires_at_ms: NOW_MS,
        ..StoredVisit::new(&first, 'C', "Bia")
    };
    let second = StoredInvite::new(2, 'D');
    let revoked = StoredVisit {
        revoked: true,
        ..StoredVisit::new(&second, 'E', "Caio")
    };
    store.put_both(&first, &expired).await;
    store.put_both(&second, &revoked).await;
    store.put_invite(&StoredInvite::new(3, 'F')).await;
    store.put_invite(&StoredInvite::new(4, 'H')).await;

    for (invite, attempt, ended) in [('F', 'G', &expired), ('H', 'I', &revoked)] {
        let entry = Entry {
            current: Some(token(ended)),
            ..entry(invite, attempt)
        };
        let entered = store.enter(entry).await;
        assert!(matches!(entered, Ok(Entered::Created(_))), "{entered:?}");
    }
}

pub async fn i10_the_invite_is_checked_before_the_visit_of_the_browser(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let expired = StoredInvite {
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(2, 'D')
    };
    store.put_invite(&expired).await;

    for (invite, answer) in [
        ('D', Entered::InviteExpired),
        ('B', Entered::InviteInvalid),
        ('Z', Entered::InviteInvalid),
    ] {
        let entry = Entry {
            current: Some(token(&visit)),
            ..entry(invite, 'E')
        };
        assert_eq!(store.enter(entry).await, Ok(answer), "{invite}");
    }
}

pub async fn i11_a_visit_ends_at_its_exact_instant(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    store.put_both(&invite, &visit).await;
    let token = token(&visit);

    assert_eq!(store.read(token, LATER_MS).await, Ok(None));
    let renamed = store.rename(token, nickname("Tarde"), LATER_MS).await;
    assert_eq!(renamed, Ok(None));
    assert_eq!(store.erase(token, LATER_MS).await, Ok(false));
    assert_eq!(store.visits().await, [named(&invite, "Bia")]);

    let last = LATER_MS - 1;
    assert_eq!(store.read(token, last).await, Ok(Some(visit.visit())));
    let renamed = store.rename(token, nickname("Bia"), last).await;
    assert_eq!(renamed, Ok(Some(visit.visit())));
    assert_eq!(store.erase(token, last).await, Ok(true));
}

pub async fn i12_revoking_an_invite_also_ends_its_visit(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    let other = StoredInvite::new(2, 'D');
    let other_visit = StoredVisit::new(&other, 'E', "Caio");
    store.put_both(&invite, &visit).await;
    store.put_both(&other, &other_visit).await;

    // Repeating it is harmless.
    for _ in 0..2 {
        assert_eq!(store.revoke(invite.id).await, Ok(true));
    }

    assert_eq!(store.read(token(&visit), NOW_MS).await, Ok(None));
    let found = store.read(token(&other_visit), NOW_MS).await;
    assert_eq!(found, Ok(Some(other_visit.visit())));
}

pub async fn i12_revoking_an_unused_invite_prevents_the_entry(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    store.put_invite(&invite).await;

    assert_eq!(store.revoke(invite.id).await, Ok(true));

    let entered = store.enter(entry('B', 'C')).await;
    assert_eq!(entered, Ok(Entered::InviteInvalid));
}

pub async fn i12_only_an_existing_invite_can_be_revoked(store: &impl Adapter) {
    let unknown = StoredInvite::new(9, 'Z');

    assert_eq!(store.revoke(unknown.id).await, Ok(false));
}

pub async fn i13_a_revoked_visit_is_neither_read_nor_changed(store: &impl Adapter) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit {
        revoked: true,
        ..StoredVisit::new(&invite, 'C', "Bia")
    };
    store.put_both(&invite, &visit).await;
    let token = token(&visit);

    assert_eq!(store.read(token, NOW_MS).await, Ok(None));
    let renamed = store.rename(token, nickname("Outra"), NOW_MS).await;
    assert_eq!(renamed, Ok(None));
    assert_eq!(store.erase(token, NOW_MS).await, Ok(false));
    assert_eq!(store.visits().await, [named(&invite, "Bia")]);
}

pub async fn i14_each_token_reaches_only_its_own_visit(store: &impl Adapter) {
    let first = StoredInvite::new(1, 'B');
    let bia = StoredVisit::new(&first, 'C', "Bia");
    let second = StoredInvite::new(2, 'D');
    let caio = StoredVisit::new(&second, 'E', "Caio");
    store.put_both(&first, &bia).await;
    store.put_both(&second, &caio).await;

    let found = store.read(token(&caio), NOW_MS).await;
    assert_eq!(found, Ok(Some(caio.visit())));
    let renamed = store.rename(token(&bia), nickname("Lua"), NOW_MS).await;
    assert!(matches!(renamed, Ok(Some(_))), "{renamed:?}");
    let rows = [named(&first, "Lua"), named(&second, "Caio")];
    assert_eq!(store.visits().await, rows);
    assert_eq!(store.erase(token(&caio), NOW_MS).await, Ok(true));
    assert_eq!(store.visits().await, [named(&first, "Lua")]);
}

pub async fn i20_an_issued_invite_can_be_used(store: &impl Adapter) {
    let expected = StoredInvite::new(1, 'B');
    let invite = Invite {
        id: expected.id,
        digest: expected.secret.digest(),
        expires_at_ms: NOW_MS + 1,
    };

    assert_eq!(store.issue(invite).await, Ok(()));

    assert_eq!(store.invites().await, [expected.id]);
    let entered = store.enter(entry('B', 'C')).await;
    assert!(matches!(entered, Ok(Entered::Created(_))), "{entered:?}");
}

pub async fn i20_purging_keeps_only_what_still_works(store: &impl Adapter) {
    let waiting = StoredInvite::new(1, 'B');
    let with_visit = StoredInvite {
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(2, 'D')
    };
    let active = StoredVisit::new(&with_visit, 'E', "Bia");
    let of_expired = StoredInvite::new(3, 'F');
    let expired = StoredVisit {
        expires_at_ms: NOW_MS,
        ..StoredVisit::new(&of_expired, 'G', "Caio")
    };
    let of_revoked = StoredInvite {
        revoked: true,
        ..StoredInvite::new(4, 'H')
    };
    let revoked = StoredVisit {
        revoked: true,
        ..StoredVisit::new(&of_revoked, 'I', "Ana")
    };
    for (invite, visit) in [
        (&with_visit, &active),
        (&of_expired, &expired),
        (&of_revoked, &revoked),
    ] {
        store.put_both(invite, visit).await;
    }
    let without_visit = [
        StoredInvite {
            expires_at_ms: NOW_MS,
            ..StoredInvite::new(5, 'J')
        },
        StoredInvite {
            used: true,
            ..StoredInvite::new(6, 'K')
        },
        StoredInvite {
            revoked: true,
            ..StoredInvite::new(7, 'L')
        },
    ];
    for invite in &without_visit {
        store.put_invite(invite).await;
    }
    store.put_invite(&waiting).await;

    let purged = store.purge(NOW_MS).await;

    let expected = Purged {
        visits: 2,
        invites: 5,
    };
    assert_eq!(purged, Ok(expected));
    assert_eq!(store.visits().await, [named(&with_visit, "Bia")]);
    assert_eq!(store.invites().await, [waiting.id, with_visit.id]);
}
