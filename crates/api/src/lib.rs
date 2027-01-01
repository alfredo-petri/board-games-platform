//! The HTTP API of the example session: configuration, routes and composition.

pub mod config;
pub mod diagnostics;
mod routes;
mod source;

use std::ffi::OsString;
use std::io;
use std::process::ExitCode;

use axum::Router;
use session_postgres::{Limits, PostgresStore};
use tokio::net::TcpListener;

use crate::config::{Config, Variables};
pub use crate::routes::{Deadlines, router};
pub use crate::source::SystemSource;

/// Runs `serve` or `migrate`.
pub fn run(_arguments: impl Iterator<Item = OsString>, _variables: Variables) -> ExitCode {
    ExitCode::SUCCESS
}

/// Must be called within a Tokio runtime. Does not connect to the database.
pub fn app(config: &Config) -> Router {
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
    router(store, SystemSource, deadlines)
}

pub async fn serve(listener: TcpListener, app: Router) -> io::Result<()> {
    axum::serve(listener, app).await
}
