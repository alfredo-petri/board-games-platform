//! The HTTP API of the example session: configuration, routes and composition.

pub mod config;
pub mod diagnostics;
mod replies;
mod routes;
mod source;

use std::ffi::{OsStr, OsString};
use std::io;
use std::process::ExitCode;

use axum::Router;
use session_postgres::{Limits, PostgresStore};
use tokio::net::TcpListener;

use crate::config::{Config, LogLevel, MigrationConfig, Variables};
use crate::diagnostics::Category;
pub use crate::routes::{Deadlines, router};
pub use crate::source::SystemSource;

/// Runs `serve` or `migrate`.
pub fn run(mut arguments: impl Iterator<Item = OsString>, variables: Variables) -> ExitCode {
    let command = arguments.next();
    match command.as_deref().and_then(OsStr::to_str) {
        Some("migrate") => migrate(&variables),
        _ => ExitCode::SUCCESS,
    }
}

fn migrate(variables: &Variables) -> ExitCode {
    let config = match MigrationConfig::from_variables(variables) {
        Ok(config) => config,
        Err(error) => {
            diagnostics::start(LogLevel::Error);
            diagnostics::report_configuration(error);
            return ExitCode::FAILURE;
        }
    };
    diagnostics::start(config.log_level);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let Ok(runtime) = runtime else {
        diagnostics::report(Category::Internal);
        return ExitCode::FAILURE;
    };
    match runtime.block_on(session_postgres::migrate(&config.database)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(cause) => {
            diagnostics::report(cause.into());
            ExitCode::FAILURE
        }
    }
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
