use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use session_postgres::PgConnectOptions;

pub type Variables = BTreeMap<OsString, OsString>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
}

/// What `serve` needs. Has no `Debug` because the database options would show the password.
pub struct Config {
    pub database: PgConnectOptions,
    pub address: SocketAddr,
    pub log_level: LogLevel,
    pub max_connections: u32,
    pub acquire_timeout: Duration,
    pub statement_timeout: Duration,
    pub request_timeout: Duration,
}

/// What `migrate` needs.
pub struct MigrationConfig {
    pub database: PgConnectOptions,
    pub log_level: LogLevel,
}

/// Names the variable and the rule it breaks, never the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfigError {
    pub variable: &'static str,
    pub rule: &'static str,
}

impl Config {
    pub fn from_variables(_variables: &Variables) -> Result<Self, ConfigError> {
        Ok(Self {
            database: PgConnectOptions::new_without_pgpass(),
            address: SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)),
            log_level: LogLevel::Warn,
            max_connections: 0,
            acquire_timeout: Duration::ZERO,
            statement_timeout: Duration::ZERO,
            request_timeout: Duration::ZERO,
        })
    }
}

impl MigrationConfig {
    pub fn from_variables(variables: &Variables) -> Result<Self, ConfigError> {
        Ok(Self {
            database: database(variables)?,
            log_level: log_level(variables)?,
        })
    }
}

fn database(variables: &Variables) -> Result<PgConnectOptions, ConfigError> {
    let url = variables.get(OsStr::new("DATABASE_URL"));
    url.and_then(|url| url.to_str())
        .filter(|url| names_host_and_database(url))
        .and_then(|url| url.parse().ok())
        .ok_or(ConfigError {
            variable: "DATABASE_URL",
            rule: "must be a postgres:// or postgresql:// URL with a host and a database",
        })
}

/// SQLx accepts any scheme and takes a missing host or database from the environment.
fn names_host_and_database(url: &str) -> bool {
    let (scheme, rest) = url.split_once("://").unwrap_or_default();
    let address = rest.split(['?', '#']).next().unwrap_or_default();
    let (authority, database) = address.split_once('/').unwrap_or_default();
    let (_, host) = authority.rsplit_once('@').unwrap_or(("", authority));
    ["postgres", "postgresql"].contains(&scheme)
        && !host.is_empty()
        && !host.starts_with(':')
        && !database.trim_start_matches('/').is_empty()
}

fn log_level(variables: &Variables) -> Result<LogLevel, ConfigError> {
    let Some(level) = variables.get(OsStr::new("LOG_LEVEL")) else {
        return Ok(LogLevel::Info);
    };
    match level.to_str() {
        Some("error") => Ok(LogLevel::Error),
        Some("warn") => Ok(LogLevel::Warn),
        Some("info") => Ok(LogLevel::Info),
        _ => Err(ConfigError {
            variable: "LOG_LEVEL",
            rule: "must be error, warn or info",
        }),
    }
}
