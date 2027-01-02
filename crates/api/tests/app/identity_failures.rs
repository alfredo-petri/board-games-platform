use std::time::Duration;

use api::config::LogLevel;
use identity_core::testing::{NOW_MS, Rows, StoredInvite, StoredVisit};
use session_core::{Cause, StoreError};
use tokio::time::Instant;

use crate::logs::Logs;
use crate::support::{DEADLINES, Fault, Reply};
use crate::upload::Upload;
use crate::visits::{
    JSON, SAME_ORIGIN, TestVisits, VISIT, WITH_SESSION, app, call, cookie, enter, entry, with_visit,
};

const MARKER: &str = "synthetic-marker-7f3a";

/// Every route, as the page calls it, by the visitor of the stored visit.
async fn call_each(visits: &TestVisits, visit: &StoredVisit) -> Vec<(&'static str, Reply)> {
    let app = app(visits);
    let cookie = cookie(visit);
    let headers = [SAME_ORIGIN, JSON, ("Cookie", cookie.as_str())];
    let mut replies = vec![("enter", enter(&app, &entry('B', 'C')).await)];
    for (method, path, body) in WITH_SESSION {
        let reply = call(&app, (method, path), &headers, body).await;
        replies.push((method, reply));
    }
    replies
}

#[tokio::test]
async fn i22_each_failure_has_a_public_code_and_only_a_category() {
    let unavailable = StoreError::Unavailable;
    let cases = [
        (StoreError::Internal, 500, "internal"),
        (StoreError::Unconfirmed, 503, "unconfirmed"),
        (unavailable(Cause::Connection), 503, "connection"),
        (unavailable(Cause::Statement), 503, "statement"),
        (unavailable(Cause::Migration), 503, "migration"),
    ];
    for (error, status, category) in cases {
        let (logs, _guard) = Logs::capture(LogLevel::Info);
        let (visits, visit) = with_visit().await;
        visits.fail_with(Fault::Fails(error));

        let replies = call_each(&visits, &visit).await;

        for (_, reply) in &replies {
            let code = match status {
                500 => "internal_error",
                _ => "service_unavailable",
            };
            reply.assert_error(status, code);
            assert_eq!(reply.header("set-cookie"), [""; 0]);
        }
        assert_eq!(logs.categories(), vec![category; replies.len()]);
    }
}

#[tokio::test]
async fn i22_a_panic_is_an_internal_error_without_its_message() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let (visits, visit) = with_visit().await;
    visits.fail_with(Fault::Panics(MARKER));

    let replies = call_each(&visits, &visit).await;

    for (_, reply) in &replies {
        reply.assert_error(500, "internal_error");
    }
    assert_eq!(logs.categories(), vec!["internal"; replies.len()]);
}

#[tokio::test(start_paused = true)]
async fn i22_every_route_answers_by_the_deadline() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let (visits, visit) = with_visit().await;
    visits.fail_with(Fault::NeverAnswers);
    let started = Instant::now();

    let replies = call_each(&visits, &visit).await;

    for (_, reply) in &replies {
        reply.assert_error(503, "service_unavailable");
    }
    let calls = u32::try_from(replies.len()).expect("few calls");
    let elapsed = started.elapsed();
    let expected = DEADLINES.request * calls;
    let tolerated = expected + Duration::from_millis(10);
    assert!((expected..=tolerated).contains(&elapsed), "{elapsed:?}");
    assert_eq!(logs.categories(), vec!["deadline"; replies.len()]);
}

#[tokio::test(start_paused = true)]
async fn i22_a_body_that_never_ends_reaches_the_deadline_but_not_the_storage() {
    let visits = TestVisits::default();
    let app = app(&visits);
    let started = Instant::now();
    let head = format!(
        "POST {VISIT} HTTP/1.1\r\nHost: localhost\r\nSec-Fetch-Site: same-origin\r\n\
         Content-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n",
    );

    let mut upload = Upload::open(&app, &head).await;
    let reply = upload.reply().await;

    reply.assert_error(503, "service_unavailable");
    assert!(started.elapsed() >= DEADLINES.request);
    assert_eq!(visits.calls(), [""; 0]);
}

#[tokio::test]
async fn i21_each_refusal_leaves_only_its_category() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let (visits, visit) = with_visit().await;
    let expired = StoredInvite {
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(2, 'D')
    };
    visits.rows().put_invite(&expired).await;
    visits.rows().put_invite(&StoredInvite::new(3, 'F')).await;
    let app = app(&visits);
    let cookie = cookie(&visit);
    let with_cookie = [SAME_ORIGIN, JSON, ("Cookie", cookie.as_str())];

    let refusals = [
        enter(&app, &entry('Z', 'C')).await,
        enter(&app, &entry('D', 'E')).await,
        call(&app, ("POST", VISIT), &with_cookie, &entry('F', 'G')).await,
        call(&app, ("POST", VISIT), &[], "").await,
        call(&app, ("GET", VISIT), &[], "").await,
        call(&app, ("POST", "/api/v1/trial-projects"), &with_cookie, "").await,
    ];

    let statuses = refusals.map(|reply| reply.status);
    assert_eq!(statuses, [404, 410, 409, 403, 401, 403]);
    assert_eq!(logs.categories(), ["access"; 6]);
}

#[tokio::test]
async fn i21_no_level_shows_the_data_of_a_visit() {
    for level in [LogLevel::Error, LogLevel::Warn, LogLevel::Info] {
        let (logs, _guard) = Logs::capture(level);
        let (visits, visit) = with_visit().await;
        let invite = StoredInvite::new(2, 'D');
        visits.rows().put_invite(&invite).await;
        let app = app(&visits);
        let named = |body: String| body.replace("Bia", MARKER);

        let entered = enter(&app, &named(entry('D', 'E'))).await;
        enter(&app, &named(entry('D', 'F'))).await;
        let bad = format!("__Host-visit={MARKER}");
        call(&app, ("GET", VISIT), &[("Cookie", bad.as_str())], "").await;
        call(&app, ("POST", VISIT), &[SAME_ORIGIN, JSON], MARKER).await;
        visits.fail_with(Fault::Fails(StoreError::Internal));
        let failed = enter(&app, &named(entry('D', 'E'))).await;

        assert_eq!((entered.status, failed.status), (201, 500));
        let text = logs.text();
        let token = visit.token().reveal();
        let digest = "2c50785a40875293a2bbace907621c10bbc81775e43e53c485cd4100543c2815";
        let id = invite.id.to_string();
        for data in [
            MARKER,
            "DAAAA",
            "EAAAA",
            "FAAAA",
            token.as_str(),
            digest,
            id.as_str(),
        ] {
            assert!(!text.contains(data), "{level:?} shows {data}: {text}");
        }
        let categories = logs.categories();
        assert_eq!(categories.last().map(String::as_str), Some("internal"));
    }
}
