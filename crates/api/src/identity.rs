//! The routes of pilot visits. They exist only while the identity mode is on.

use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::any;
use identity_core::VisitStore;
use session_core::Source;

/// Not implemented yet: answers 501 to every request.
pub fn identity_router<S, G>(
    _store: S,
    _source: G,
    _deadline: Duration,
    _lifetime: Duration,
) -> Router
where
    S: VisitStore,
    G: Source,
{
    let unfinished = || async { StatusCode::NOT_IMPLEMENTED };
    Router::new()
        .route("/api/v1/visit", any(unfinished))
        .route("/api/v1/trial-projects", any(unfinished))
}
