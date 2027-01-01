use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use session_core::{SessionStore, Source};

#[derive(Clone, Copy, Debug)]
pub struct Deadlines {
    /// The absolute limit of each response.
    pub request: Duration,
    /// Added to `request`, the absolute limit of the task that writes.
    pub statement: Duration,
}

pub fn router<S, G>(_store: S, _source: G, _deadlines: Deadlines) -> Router
where
    S: SessionStore,
    G: Source,
{
    Router::new().fallback(|| async { StatusCode::NOT_IMPLEMENTED })
}
