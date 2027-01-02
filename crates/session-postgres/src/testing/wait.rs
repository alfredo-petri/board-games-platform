use std::time::Duration;

use sqlx::postgres::PgConnection;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep};

const INTERVAL: Duration = Duration::from_millis(10);

/// Waits for the condition and fails after ten seconds without it.
pub async fn eventually(what: &str, mut condition: impl AsyncFnMut() -> bool) {
    let limit = Instant::now() + Duration::from_secs(10);
    while !condition().await {
        assert!(Instant::now() < limit, "this did not happen: {what}");
        sleep(INTERVAL).await;
    }
}

/// Waits until the statements of the database that are blocked by a lock wait for exactly these
/// events, in alphabetical order, and returns their processes in the same order.
///
/// An insertion held by the barrier waits for `advisory`; one that conflicts with an unconfirmed
/// row, for `transactionid`; and one blocked by a table lock, for `relation`.
pub async fn wait_for_locks(observer: &mut PgConnection, expected: &[&str]) -> Vec<i32> {
    // The statements under observation are cancelled at most three seconds after they start.
    let limit = Instant::now() + Duration::from_secs(5);
    loop {
        let waiting: Vec<(i32, String)> = sqlx::query_as(
            "SELECT pid, wait_event FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'
             ORDER BY wait_event, query_start",
        )
        .fetch_all(&mut *observer)
        .await
        .expect("observe the waits for locks");
        if waiting.iter().map(|(_, event)| event).eq(expected) {
            return waiting.into_iter().map(|(process, _)| process).collect();
        }
        assert!(
            Instant::now() < limit,
            "expected waits for {expected:?}, the last ones were {waiting:?}",
        );
        sleep(INTERVAL).await;
    }
}

/// Whether the operation waits for a row that the test changed in a transaction still open.
///
/// Returns false as soon as the operation ends without waiting.
pub async fn waits_for_the_holder<T>(
    observer: &mut PgConnection,
    operation: &JoinHandle<T>,
) -> bool {
    let limit = Instant::now() + Duration::from_secs(5);
    while !operation.is_finished() {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                SELECT FROM pg_stat_activity
                WHERE datname = current_database() AND wait_event_type = 'Lock'
                    AND wait_event = 'transactionid'
             )",
        )
        .fetch_one(&mut *observer)
        .await
        .expect("observe the waits for locks");
        if waiting {
            return true;
        }
        assert!(
            Instant::now() < limit,
            "the operation neither waits nor ends"
        );
        sleep(INTERVAL).await;
    }
    false
}
