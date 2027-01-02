use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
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
    /// Absent unless the identity mode is on.
    pub identity: Option<IdentityConfig>,
}

/// Has no default: how long a visit lasts is a decision, not a technical limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentityConfig {
    pub visit_lifetime: Duration,
}

/// What `migrate` needs.
pub struct MigrationConfig {
    pub database: PgConnectOptions,
    pub log_level: LogLevel,
}

/// What `access issue` needs.
pub struct IssueConfig {
    pub database: PgConnectOptions,
    pub log_level: LogLevel,
    pub invite_lifetime: Duration,
}

/// Names the variable and the rule it breaks, never the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfigError {
    pub variable: &'static str,
    pub rule: &'static str,
}

impl Config {
    pub fn from_variables(variables: &Variables) -> Result<Self, ConfigError> {
        let config = Self {
            database: database(variables)?,
            address: SocketAddr::new(host(variables)?, PORT.read(variables)?),
            log_level: log_level(variables)?,
            max_connections: MAX_CONNECTIONS.read(variables)?,
            acquire_timeout: ACQUIRE_TIMEOUT.read_ms(variables)?,
            statement_timeout: STATEMENT_TIMEOUT.read_ms(variables)?,
            request_timeout: REQUEST_TIMEOUT.read_ms(variables)?,
            identity: identity(variables)?,
        };
        for (integer, timeout) in [
            (ACQUIRE_TIMEOUT, config.acquire_timeout),
            (STATEMENT_TIMEOUT, config.statement_timeout),
        ] {
            if timeout >= config.request_timeout {
                return Err(ConfigError {
                    variable: integer.variable,
                    rule: "must be less than REQUEST_TIMEOUT_MS",
                });
            }
        }
        Ok(config)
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

impl IssueConfig {
    pub fn from_variables(variables: &Variables) -> Result<Self, ConfigError> {
        if !is_synthetic(variables)? {
            return Err(NOT_SYNTHETIC);
        }
        Ok(Self {
            database: database(variables)?,
            log_level: log_level(variables)?,
            invite_lifetime: INVITE_TTL.read_minutes(variables)?,
        })
    }
}

const NOT_SYNTHETIC: ConfigError = ConfigError {
    variable: "IDENTITY_MODE",
    rule: "must be synthetic, or absent to keep identity off",
};

fn identity(variables: &Variables) -> Result<Option<IdentityConfig>, ConfigError> {
    if !is_synthetic(variables)? {
        return Ok(None);
    }
    let visit_lifetime = VISIT_TTL.read_minutes(variables)?;
    Ok(Some(IdentityConfig { visit_lifetime }))
}

fn is_synthetic(variables: &Variables) -> Result<bool, ConfigError> {
    match variables.get(OsStr::new(NOT_SYNTHETIC.variable)) {
        None => Ok(false),
        Some(mode) if mode == "synthetic" => Ok(true),
        Some(_) => Err(NOT_SYNTHETIC),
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

fn host(variables: &Variables) -> Result<IpAddr, ConfigError> {
    let Some(host) = variables.get(OsStr::new("HOST")) else {
        return Ok(IpAddr::V4(Ipv4Addr::LOCALHOST));
    };
    let address = host.to_str().and_then(|host| host.parse().ok());
    address.ok_or(ConfigError {
        variable: "HOST",
        rule: "must be a literal IP address",
    })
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

/// A variable with a decimal integer between two limits, both allowed.
struct Integer {
    variable: &'static str,
    limits: (u32, u32),
    /// Without one, the variable is required.
    default: Option<u32>,
    rule: &'static str,
}

const PORT: Integer = Integer {
    variable: "PORT",
    limits: (1, 65_535),
    default: Some(3000),
    rule: "must be a decimal integer within [1,65535]",
};
const MAX_CONNECTIONS: Integer = Integer {
    variable: "DB_MAX_CONNECTIONS",
    limits: (1, 16),
    default: Some(4),
    rule: "must be a decimal integer within [1,16]",
};
const ACQUIRE_TIMEOUT: Integer = Integer {
    variable: "DB_ACQUIRE_TIMEOUT_MS",
    limits: (100, 2000),
    default: Some(500),
    rule: "must be a decimal integer within [100,2000]",
};
const STATEMENT_TIMEOUT: Integer = Integer {
    variable: "DB_STATEMENT_TIMEOUT_MS",
    limits: (100, 3000),
    default: Some(1000),
    rule: "must be a decimal integer within [100,3000]",
};
const REQUEST_TIMEOUT: Integer = Integer {
    variable: "REQUEST_TIMEOUT_MS",
    limits: (500, 5000),
    default: Some(4000),
    rule: "must be a decimal integer within [500,5000]",
};

const VISIT_TTL: Integer = Integer {
    variable: "VISIT_TTL_MINUTES",
    limits: (1, 1440),
    default: None,
    rule: "must be set to a decimal integer within [1,1440]",
};
const INVITE_TTL: Integer = Integer {
    variable: "INVITE_TTL_MINUTES",
    limits: (1, 10_080),
    default: None,
    rule: "must be set to a decimal integer within [1,10080]",
};

impl Integer {
    fn read<T: TryFrom<u32>>(&self, variables: &Variables) -> Result<T, ConfigError> {
        let (lowest, highest) = self.limits;
        let number = match variables.get(OsStr::new(self.variable)) {
            None => self.default,
            // The digits are checked because Rust would also accept a plus sign.
            Some(value) => value
                .to_str()
                .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))
                .and_then(|text| text.parse::<u32>().ok())
                .filter(|number| (lowest..=highest).contains(number)),
        };
        let number = number.and_then(|number| T::try_from(number).ok());
        number.ok_or(ConfigError {
            variable: self.variable,
            rule: self.rule,
        })
    }

    fn read_ms(&self, variables: &Variables) -> Result<Duration, ConfigError> {
        self.read(variables).map(Duration::from_millis)
    }

    fn read_minutes(&self, variables: &Variables) -> Result<Duration, ConfigError> {
        let minutes: u64 = self.read(variables)?;
        Ok(Duration::from_secs(minutes * 60))
    }
}
