use std::thread;

use api::config::LogLevel;
use serde_json::json;
use session_core::{Cause, StoreError};

use crate::logs::Logs;
use crate::support::{Fault, READY, REFERENCE, SESSION, TestStore, app, get, put, request, send};

const MARKER: &str = "synthetic-marker-7f3a";
const DIGEST: &str = "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd";

#[tokio::test]
async fn s19_each_failure_has_a_public_code_and_only_a_category_in_the_diagnostics() {
    let unavailable = StoreError::Unavailable;
    let cases = [
        (StoreError::Internal, "internal"),
        (StoreError::Unconfirmed, "unconfirmed"),
        (unavailable(Cause::Connection), "connection"),
        (unavailable(Cause::Statement), "statement"),
        (unavailable(Cause::Migration), "migration"),
    ];

    for (error, category) in cases {
        for (method, path) in [("PUT", SESSION), ("GET", SESSION), ("GET", READY)] {
            let (logs, _guard) = Logs::capture(LogLevel::Info);
            let store = TestStore::default();
            store.fail_with(Fault::Fails(error));

            let reply = send(&app(&store), request(method, path, &[REFERENCE])).await;

            // Only the operations of the session reveal that the error was internal.
            if error == StoreError::Internal && path == SESSION {
                reply.assert_error(500, "internal_error");
            } else {
                reply.assert_error(503, "service_unavailable");
            }
            assert_eq!(logs.categories(), [category], "{method} {path}");
        }
    }
}

#[tokio::test]
async fn s19_a_panic_is_an_internal_error_without_its_message() {
    for method in ["PUT", "GET"] {
        let (logs, _guard) = Logs::capture(LogLevel::Info);
        let store = TestStore::default();
        store.fail_with(Fault::Panics(MARKER));

        let reply = send(&app(&store), request(method, SESSION, &[REFERENCE])).await;

        reply.assert_error(500, "internal_error");
        assert_eq!(logs.categories(), ["internal"], "{method}");
    }
}

#[tokio::test]
async fn s19_an_internal_error_of_the_readiness_only_makes_the_api_not_ready() {
    for fault in [Fault::Fails(StoreError::Internal), Fault::Panics(MARKER)] {
        let (logs, _guard) = Logs::capture(LogLevel::Info);
        let store = TestStore::default();
        let app = app(&store);
        store.fail_with(fault);

        let ready = send(&app, request("GET", READY, &[])).await;
        let live = send(&app, request("GET", "/health/live", &[])).await;

        ready.assert_error(503, "service_unavailable");
        assert_eq!(live.status, 200, "{fault:?}");
        assert_eq!(live.body, json!({ "status": "ok" }));
        live.assert_headers();
        assert_eq!(logs.categories(), ["internal"], "{fault:?}");
        assert_eq!(store.calls(), ["ready"], "{fault:?}");
    }
}

#[tokio::test]
async fn s19_no_level_shows_forbidden_data_or_the_events_of_the_libraries() {
    for level in [LogLevel::Error, LogLevel::Warn, LogLevel::Info] {
        let (logs, _guard) = Logs::capture(level);
        let store = TestStore::default();
        let app = app(&store);

        let created = put(&app, REFERENCE).await;
        let found = get(&app, REFERENCE).await;
        let with_marker = format!("/{MARKER}?reference={REFERENCE}");
        send(&app, request("GET", &with_marker, &[REFERENCE, MARKER])).await;
        send(&app, request("PUT", SESSION, &[REFERENCE, MARKER])).await;
        tracing::error!(target: "sqlx::query", statement = MARKER, "slow statement");
        tracing::warn!(target: "sqlx::pool::connection", error = MARKER);
        tracing::info!(target: "hyper::proto", "{MARKER}");
        tracing::error_span!(target: "tower::service", "call", value = MARKER).in_scope(|| {
            tracing::error!(target: "axum::serve", "{MARKER}");
        });
        store.fail_with(Fault::Fails(StoreError::Internal));
        let failed = put(&app, REFERENCE).await;

        let text = logs.text();
        let forbidden = [MARKER, REFERENCE, DIGEST, "Brisa", "00000000-0000-4000"];
        for data in forbidden {
            assert!(!text.contains(data), "{level:?} shows {data}: {text}");
        }
        assert_eq!((created.status, found.status), (201, 200));
        assert_eq!(failed.status, 500);
        let categories = logs.categories();
        assert_eq!(categories.last().map(String::as_str), Some("internal"));
    }
}

#[test]
fn s19_a_thread_without_a_capture_does_not_silence_the_others() {
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let event = || tracing::error!(target: "api::diagnostics", category = %"internal");

    // The first to reach the event, as a test that captures nothing and runs at the same time.
    thread::spawn(event).join().expect("the thread ends");
    event();

    assert_eq!(logs.categories(), ["internal"]);
}
