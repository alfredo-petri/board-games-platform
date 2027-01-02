//! The commands of whoever operates the pilot. They are the only way to make an invite.

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::time::Duration;

use identity_core::{InviteStore, issue_invite};
use session_core::{Source, StoreError};
use session_postgres::{Limits, PgConnectOptions, PostgresStore, migrator};
use tokio::runtime::Builder;
use tokio::time::timeout;
use uuid::Uuid;

use crate::SystemSource;
use crate::commands::{Failure, UNKNOWN_COMMAND};
use crate::config::{ConfigError, IssueConfig, MigrationConfig, Variables};
use crate::diagnostics::{self, Category};

const LIMITS: Limits = Limits {
    max_connections: 1,
    acquire_timeout: Duration::from_secs(2),
    statement_timeout: Duration::from_secs(5),
};
/// The absolute limit of a command, above the sum of the limits of its statements.
const DEADLINE: Duration = Duration::from_secs(30);

pub fn access(arguments: &[OsString], variables: &Variables) -> Result<(), Failure> {
    match arguments {
        [action] if action == "issue" => issue(variables),
        [action, id] if action == "revoke" => revoke(id, variables),
        [action] if action == "purge" => purge(variables),
        _ => Err(UNKNOWN_COMMAND.into()),
    }
}

fn issue(variables: &Variables) -> Result<(), Failure> {
    let config = IssueConfig::from_variables(variables)?;
    diagnostics::start(config.log_level);
    let lifetime_ms = i64::try_from(config.invite_lifetime.as_millis());
    let lifetime_ms = lifetime_ms.map_err(|_| Category::Internal)?;
    let (id, invite) = run(config.database, async |store| {
        issue_invite(&store, &SystemSource, lifetime_ms).await
    })?;
    // The only time that the secret is shown. It is not stored anywhere.
    write(&format!("id={id}\npath=/entrar#{}\n", invite.reveal()))
}

fn revoke(id: &OsStr, variables: &Variables) -> Result<(), Failure> {
    let config = MigrationConfig::from_variables(variables)?;
    diagnostics::start(config.log_level);
    let id = id.to_str().and_then(|id| Uuid::parse_str(id).ok());
    let id = id.ok_or(UNKNOWN_INVITE)?;
    if run(config.database, async |store| store.revoke(id).await)? {
        Ok(())
    } else {
        Err(UNKNOWN_INVITE.into())
    }
}

const UNKNOWN_INVITE: ConfigError = ConfigError {
    variable: "id",
    rule: "must be the id of an invite",
};

fn purge(variables: &Variables) -> Result<(), Failure> {
    let config = MigrationConfig::from_variables(variables)?;
    diagnostics::start(config.log_level);
    let purged = run(config.database, async |store| {
        store.purge(SystemSource.now_ms()).await
    })?;
    write(&format!(
        "visits={}\ninvites={}\n",
        purged.visits, purged.invites,
    ))
}

/// Runs one operation over the storage, within the limits of a command.
fn run<T>(
    database: PgConnectOptions,
    operation: impl AsyncFnOnce(PostgresStore) -> Result<T, StoreError>,
) -> Result<T, Failure> {
    let runtime = Builder::new_current_thread().enable_all().build();
    let runtime = runtime.map_err(|_| Category::Internal)?;
    let result = runtime.block_on(async {
        let store = PostgresStore::new(database, LIMITS, migrator());
        timeout(DEADLINE, operation(store)).await
    });
    let result = result.map_err(|_| Category::Deadline)?;
    result.map_err(|error| Category::from(error).into())
}

fn write(text: &str) -> Result<(), Failure> {
    let written = io::stdout().lock().write_all(text.as_bytes());
    written.map_err(|_| Category::Internal.into())
}
