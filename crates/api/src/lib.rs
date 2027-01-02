//! The HTTP API and the commands: configuration, routes and composition.

mod access;
mod commands;
pub mod config;
pub mod diagnostics;
mod identity;
mod replies;
mod routes;
mod source;

use std::io;

use axum::Router;
use session_postgres::{Limits, PostgresStore};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

pub use crate::commands::run;
use crate::config::Config;
pub use crate::identity::identity_router;
pub use crate::routes::{Deadlines, router};
pub use crate::source::SystemSource;

/// Must be called within a Tokio runtime. Does not connect to the database.
pub fn app(config: &Config) -> Router {
    compose(config).0
}

/// Also returns what ends with the last connection and the last write of the routes.
fn compose(config: &Config) -> (Router, oneshot::Receiver<()>) {
    let limits = Limits {
        max_connections: config.max_connections,
        acquire_timeout: config.acquire_timeout,
        statement_timeout: config.statement_timeout,
    };
    let deadlines = Deadlines {
        request: config.request_timeout,
        statement: config.statement_timeout,
    };
    let store = PostgresStore::new(
        config.database.clone(),
        limits,
        session_postgres::migrator(),
    );
    let identity = config.identity.map(|identity| {
        let lifetime = identity.visit_lifetime;
        identity_router(store.clone(), SystemSource, deadlines.request, lifetime)
    });
    let (router, finished) = routes::router_in_use(store, SystemSource, deadlines);
    // A connection holds all the routes, so `finished` also waits for the requests of visits.
    let router = match identity {
        Some(identity) => router.merge(identity),
        None => router,
    };
    (router, finished)
}

pub async fn serve(listener: TcpListener, app: Router) -> io::Result<()> {
    axum::serve(listener, app).await
}
