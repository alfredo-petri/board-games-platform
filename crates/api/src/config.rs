use std::collections::BTreeMap;
use std::ffi::OsString;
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
    pub fn from_variables(_variables: &Variables) -> Result<Self, ConfigError> {
        Ok(Self {
            database: PgConnectOptions::new_without_pgpass(),
            log_level: LogLevel::Warn,
        })
    }
}
