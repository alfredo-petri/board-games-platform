use api::config::LogLevel;
use session_core::{Cause, StoreError};

use crate::logs::Logs;
use crate::support::{Fault, READY, REFERENCE, SESSION, TestStore, app, get, put, request, send};

const MARKER: &str = "synthetic-marker-7f3a";
const DIGEST: &str = "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd";

#[tokio::test]
async fn s19_each_failure_has_a_public_code_and_only_a_category_in_the_diagnostics() {
    let unavailable = StoreError::Unavailable;
    let cases = [
        (StoreError::Internal, 500, "internal"),
        (StoreError::Unconfirmed, 503, "unconfirmed"),
        (unavailable(Cause::Connection), 503, "connection"),
        (unavailable(Cause::Statement), 503, "statement"),
        (unavailable(Cause::Migration), 503, "migration"),
    ];

    for (error, status, category) in cases {
        for (method, path) in [("PUT", SESSION), ("GET", SESSION), ("GET", READY)] {
            // The contract declares no internal error for the readiness.
            if path == READY && error == StoreError::Internal {
                continue;
            }
            let (logs, _guard) = Logs::capture(LogLevel::Info);
            let store = TestStore::default();
            store.fail_with(Fault::Fails(error));

            let reply = send(&app(&store), request(method, path, &[REFERENCE])).await;

            if status == 500 {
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
