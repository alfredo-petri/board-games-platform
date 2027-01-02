use std::ffi::OsString;
use std::process::ExitCode;

use tokio::net::TcpListener;
use tokio::runtime::Builder;
use tokio::signal::unix::{SignalKind, signal};
use tokio::time::timeout;

use crate::access::access;
use crate::config::{Config, ConfigError, LogLevel, MigrationConfig, Variables};
use crate::diagnostics::{self, Category};

/// What ends a command, already without any detail that could not be shown.
pub enum Failure {
    Configuration(ConfigError),
    Other(Category),
}

pub const UNKNOWN_COMMAND: ConfigError = ConfigError {
    variable: "command",
    rule: "must be serve, migrate, access issue, access revoke with an id, or access purge",
};

impl From<ConfigError> for Failure {
    fn from(error: ConfigError) -> Self {
        Self::Configuration(error)
    }
}

impl From<Category> for Failure {
    fn from(category: Category) -> Self {
        Self::Other(category)
    }
}

/// Runs `serve`, `migrate` or `access`.
pub fn run(arguments: impl Iterator<Item = OsString>, variables: Variables) -> ExitCode {
    let arguments: Vec<OsString> = arguments.collect();
    let result = match arguments.as_slice() {
        [command] if command == "serve" => serve(&variables),
        [command] if command == "migrate" => migrate(&variables),
        [command, action @ ..] if command == "access" => access(action, &variables),
        _ => Err(UNKNOWN_COMMAND.into()),
    };
    let Err(failure) = result else {
        return ExitCode::SUCCESS;
    };
    // Without a valid configuration, the command has not started the diagnostics.
    diagnostics::start(LogLevel::Error);
    match failure {
        Failure::Configuration(error) => diagnostics::report_configuration(error),
        Failure::Other(category) => diagnostics::report(category),
    }
    ExitCode::FAILURE
}

fn migrate(variables: &Variables) -> Result<(), Failure> {
    let config = MigrationConfig::from_variables(variables)?;
    diagnostics::start(config.log_level);
    let runtime = Builder::new_current_thread().enable_all().build();
    let runtime = runtime.map_err(|_| Category::Internal)?;
    let migrated = runtime.block_on(session_postgres::migrate(&config.database));
    migrated.map_err(|cause| Category::from(cause).into())
}

fn serve(variables: &Variables) -> Result<(), Failure> {
    let config = Config::from_variables(variables)?;
    diagnostics::start(config.log_level);
    let runtime = Builder::new_multi_thread().enable_all().build();
    let runtime = runtime.map_err(|_| Category::Internal)?;
    let served = runtime.block_on(listen(&config));
    // Whatever is left has already had all the time it could take.
    runtime.shutdown_background();
    served
}

/// Serves until the process is asked to stop, and then lets the requests and writes finish.
async fn listen(config: &Config) -> Result<(), Failure> {
    let mut terminate = signal(SignalKind::terminate()).map_err(|_| Category::Internal)?;
    let mut interrupt = signal(SignalKind::interrupt()).map_err(|_| Category::Internal)?;
    let listener = TcpListener::bind(config.address).await;
    let listener = listener.map_err(|_| ConfigError {
        variable: "PORT",
        rule: "must be free and allowed at the address in HOST",
    })?;
    let (app, finished) = crate::compose(config);
    // Dropping the server closes the port. Its connections end after the request in course.
    tokio::select! {
        _ = crate::serve(listener, app) => {}
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
    }
    let _ = timeout(config.request_timeout + config.statement_timeout, finished).await;
    Ok(())
}
