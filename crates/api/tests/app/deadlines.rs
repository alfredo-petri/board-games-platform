use std::time::Duration;

use api::config::LogLevel;
use api::{Deadlines, router};
use session_core::testing::FixtureSource;
use tokio::time::{Instant, sleep_until, timeout};

use crate::logs::Logs;
use crate::support::{
    DEADLINES, Fault, READY, REFERENCE, SESSION, TestStore, app, get, put, request, send,
};
use crate::upload::Upload;

/// Timers have a resolution of one millisecond.
#[track_caller]
fn assert_elapsed(started: Instant, now: Instant, expected: Duration) {
    let elapsed = now - started;
    let tolerated = expected + Duration::from_millis(2);
    assert!(
        (expected..=tolerated).contains(&elapsed),
        "expected {expected:?}, took {elapsed:?}",
    );
}

/// An instant at which even the task that writes must have ended.
fn after_the_ceiling(started: Instant) -> Instant {
    started + DEADLINES.request + DEADLINES.statement + Duration::from_millis(10)
}

fn unconfirmed(logs: &Logs) -> usize {
    let categories = logs.categories();
    let named = categories.iter().filter(|name| *name == "unconfirmed");
    named.count()
}

#[tokio::test(start_paused = true)]
async fn s09_a_put_without_an_answer_ends_at_the_deadline_and_its_task_at_the_ceiling() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let store = TestStore::default();
    let app = app(&store);
    store.fail_with(Fault::NeverAnswers);
    let started = Instant::now();

    let reply = put(&app, REFERENCE).await;

    reply.assert_error(503, "service_unavailable");
    assert_elapsed(started, Instant::now(), DEADLINES.request);
    assert_eq!(store.interrupted(), None, "the response ended the write");
    assert_eq!(unconfirmed(&logs), 0);

    let ceiling = DEADLINES.request + DEADLINES.statement;
    sleep_until(started + ceiling + Duration::from_millis(10)).await;
    let interrupted = store.interrupted().expect("the task ends at the ceiling");
    assert_elapsed(started, interrupted, ceiling);
    assert_eq!(unconfirmed(&logs), 1);

    store.recover();
    assert_eq!(put(&app, REFERENCE).await.status, 201);
}

#[tokio::test(start_paused = true)]
async fn s09_a_read_without_an_answer_is_interrupted_at_the_deadline() {
    for path in [SESSION, READY] {
        let (logs, _guard) = Logs::capture(LogLevel::Info);
        let store = TestStore::default();
        let app = app(&store);
        store.fail_with(Fault::NeverAnswers);
        let started = Instant::now();

        let reply = send(&app, request("GET", path, &[REFERENCE])).await;

        reply.assert_error(503, "service_unavailable");
        assert_elapsed(started, Instant::now(), DEADLINES.request);
        let interrupted = store.interrupted().expect("the read was interrupted");
        assert_elapsed(started, interrupted, DEADLINES.request);
        assert_eq!(logs.categories(), ["deadline"], "{path}");
    }
}

#[tokio::test(start_paused = true)]
async fn s09_a_write_slower_than_the_request_still_finishes_and_is_found() {
    let store = TestStore::default();
    let deadlines = Deadlines {
        request: Duration::from_millis(1200),
        statement: Duration::from_millis(1000),
    };
    let app = router(store.clone(), FixtureSource::default(), deadlines);
    // 450 ms to acquire a connection and 1050 ms in statements, each within its own limit.
    store.fail_with(Fault::Delays(Duration::from_millis(450 + 1050)));
    let started = Instant::now();

    let reply = put(&app, REFERENCE).await;

    reply.assert_error(503, "service_unavailable");
    assert_elapsed(started, Instant::now(), deadlines.request);
    store.recover();
    get(&app, REFERENCE)
        .await
        .assert_error(404, "session_not_found");

    sleep_until(started + Duration::from_millis(1510)).await;
    let found = get(&app, REFERENCE).await;
    assert_eq!(found.status, 200);
    assert_eq!(found.body["id"], "00000000-0000-4000-8000-000000000001");
}

#[tokio::test(start_paused = true)]
async fn s09_a_client_that_leaves_does_not_stop_the_write() {
    let store = TestStore::default();
    let app = app(&store);
    store.fail_with(Fault::Delays(Duration::from_millis(1000)));

    let left = timeout(Duration::from_millis(100), put(&app, REFERENCE)).await;

    assert!(left.is_err(), "the response came before the client left");
    store.recover();
    sleep_until(Instant::now() + Duration::from_millis(1000)).await;
    assert_eq!(get(&app, REFERENCE).await.status, 200);
}

#[tokio::test(start_paused = true)]
async fn s09_no_wait_exceeds_the_deadline_at_the_limits_of_the_configuration() {
    for (request_ms, statement_ms) in [(500, 100), (500, 499), (5000, 100), (5000, 3000)] {
        let store = TestStore::default();
        let deadlines = Deadlines {
            request: Duration::from_millis(request_ms),
            statement: Duration::from_millis(statement_ms),
        };
        let app = router(store.clone(), FixtureSource::default(), deadlines);
        store.fail_with(Fault::NeverAnswers);

        for (method, path) in [("PUT", SESSION), ("GET", SESSION), ("GET", READY)] {
            let started = Instant::now();
            let reply = send(&app, request(method, path, &[REFERENCE])).await;
            reply.assert_error(503, "service_unavailable");
            assert_elapsed(started, Instant::now(), deadlines.request);
        }

        let started = Instant::now();
        let live = send(&app, request("GET", "/health/live", &[])).await;
        assert_eq!(live.status, 200);
        assert_elapsed(started, Instant::now(), Duration::ZERO);
    }
}

#[tokio::test(start_paused = true)]
async fn s09_an_invalid_reference_is_refused_while_the_body_is_pending() {
    let cases: [&[&str]; 3] = [&[], &["invalid"], &[REFERENCE, REFERENCE]];
    for references in cases {
        let store = TestStore::default();
        let app = app(&store);
        let started = Instant::now();

        let mut upload = Upload::start(&app, references).await;
        let reply = upload.reply().await;

        reply.assert_error(400, "invalid_request");
        assert_elapsed(started, Instant::now(), Duration::ZERO);
        sleep_until(after_the_ceiling(started)).await;
        assert_eq!(store.calls(), [""; 0]);
    }
}

#[tokio::test(start_paused = true)]
async fn s09_the_first_byte_of_a_body_is_refused_without_waiting_for_its_end() {
    for wait in [Duration::ZERO, Duration::from_millis(3000)] {
        let store = TestStore::default();
        let app = app(&store);
        let started = Instant::now();

        let mut upload = Upload::start(&app, &[REFERENCE]).await;
        sleep_until(started + wait).await;
        upload.send_byte().await;
        let reply = upload.reply().await;

        reply.assert_error(400, "invalid_request");
        assert_elapsed(started, Instant::now(), wait);
        sleep_until(after_the_ceiling(started)).await;
        assert_eq!(store.calls(), [""; 0]);
    }
}

#[tokio::test(start_paused = true)]
async fn s09_a_body_without_a_byte_or_an_end_reaches_the_deadline_but_not_the_storage() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let store = TestStore::default();
    let app = app(&store);
    let started = Instant::now();

    let mut upload = Upload::start(&app, &[REFERENCE]).await;
    let reply = upload.reply().await;

    reply.assert_error(503, "service_unavailable");
    assert_elapsed(started, Instant::now(), DEADLINES.request);
    assert_eq!(logs.categories(), ["deadline"]);

    sleep_until(after_the_ceiling(started)).await;
    assert_eq!(store.calls(), [""; 0]);
    // An end that comes too late must not start the write either.
    let _ = upload.end().await;
    sleep_until(after_the_ceiling(Instant::now())).await;
    assert_eq!(store.calls(), [""; 0]);
    assert_eq!(logs.categories(), ["deadline"]);
    let checked = get(&app, REFERENCE).await;
    checked.assert_error(404, "session_not_found");
}

#[tokio::test(start_paused = true)]
async fn s09_a_declared_body_is_refused_only_when_a_byte_arrives() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let store = TestStore::default();
    let app = app(&store);
    let started = Instant::now();

    let mut upload = Upload::announce(&app, REFERENCE, 1).await;
    let reply = upload.reply().await;

    reply.assert_error(503, "service_unavailable");
    assert_elapsed(started, Instant::now(), DEADLINES.request);
    sleep_until(after_the_ceiling(started)).await;
    assert_eq!(store.calls(), [""; 0]);
    assert_eq!(logs.categories(), ["deadline"]);
}

#[tokio::test(start_paused = true)]
async fn s09_a_client_that_leaves_before_the_end_of_the_body_writes_nothing() {
    let store = TestStore::default();
    let app = app(&store);
    let started = Instant::now();

    let mut upload = Upload::start(&app, &[REFERENCE]).await;
    let early = timeout(Duration::from_millis(1000), upload.reply()).await;
    assert!(early.is_err(), "the response did not wait: {early:?}");
    drop(upload);

    sleep_until(after_the_ceiling(started)).await;
    assert_eq!(store.calls(), [""; 0]);
    let checked = get(&app, REFERENCE).await;
    checked.assert_error(404, "session_not_found");
}

#[tokio::test(start_paused = true)]
async fn s09_an_empty_body_that_ends_late_still_creates_the_session() {
    let store = TestStore::default();
    let app = app(&store);
    let wait = Duration::from_millis(3000);
    let started = Instant::now();

    let mut upload = Upload::start(&app, &[REFERENCE]).await;
    let early = timeout(wait, upload.reply()).await;
    assert!(early.is_err(), "the response did not wait: {early:?}");
    assert_eq!(store.calls(), [""; 0]);
    upload.end().await.expect("end the body");
    let created = upload.reply().await;

    assert_eq!(created.status, 201);
    assert_elapsed(started, Instant::now(), wait);
    created.assert_headers();
    let found = get(&app, REFERENCE).await;
    assert_eq!((found.status, &found.body), (200, &created.body));
}

#[tokio::test(start_paused = true)]
async fn s09_the_wait_for_the_body_consumes_the_deadline_and_the_ceiling() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let store = TestStore::default();
    let app = app(&store);
    store.fail_with(Fault::NeverAnswers);
    let started = Instant::now();

    let mut upload = Upload::start(&app, &[REFERENCE]).await;
    sleep_until(started + Duration::from_millis(3000)).await;
    upload.end().await.expect("end the body");
    let reply = upload.reply().await;

    reply.assert_error(503, "service_unavailable");
    assert_elapsed(started, Instant::now(), DEADLINES.request);
    assert_eq!(store.interrupted(), None, "the response ended the write");

    sleep_until(after_the_ceiling(started)).await;
    let interrupted = store.interrupted().expect("the task ends at the ceiling");
    let ceiling = DEADLINES.request + DEADLINES.statement;
    assert_elapsed(started, interrupted, ceiling);
    assert_eq!(unconfirmed(&logs), 1);
}
