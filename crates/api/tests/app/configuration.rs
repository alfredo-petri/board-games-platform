use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::time::Duration;

use api::config::{
    Config, ConfigError, IdentityConfig, IssueConfig, LogLevel, MigrationConfig, Variables,
};

const URL: &str = "postgres://user:synthetic-secret@db.example:6543/sessions";

fn variables(changes: &[(&str, &str)]) -> Variables {
    let mut variables = Variables::from([("DATABASE_URL".into(), URL.into())]);
    for (name, value) in changes {
        variables.insert(name.into(), value.into());
    }
    variables
}

fn accept(changes: &[(&str, &str)]) -> Config {
    match Config::from_variables(&variables(changes)) {
        Ok(config) => config,
        Err(error) => panic!("{changes:?} was refused: {error:?}"),
    }
}

/// Requires an error about the variable that does not show its value.
#[track_caller]
fn refuse(result: Result<impl Sized, ConfigError>, variable: &str, value: &str) {
    let Err(error) = result else {
        panic!("{variable}={value:?} was accepted");
    };
    assert_eq!(error.variable, variable, "{value:?}");
    assert!(!error.rule.is_empty(), "{variable} has no rule");
    let shown = format!("{error:?}");
    assert!(value.len() < 4 || !shown.contains(value), "{shown}");
    assert!(!shown.contains("synthetic-secret"), "{shown}");
}

#[test]
fn s15_absent_variables_have_their_defaults() {
    let config = accept(&[]);

    assert_eq!(config.database.get_host(), "db.example");
    assert_eq!(config.database.get_port(), 6543);
    assert_eq!(config.database.get_database(), Some("sessions"));
    assert_eq!(config.address.to_string(), "127.0.0.1:3000");
    assert_eq!(config.log_level, LogLevel::Info);
    assert_eq!(config.max_connections, 4);
    assert_eq!(config.acquire_timeout, Duration::from_millis(500));
    assert_eq!(config.statement_timeout, Duration::from_millis(1000));
    assert_eq!(config.request_timeout, Duration::from_millis(4000));
}

#[test]
fn s15_the_inclusive_limits_are_accepted() {
    let lowest = accept(&[
        ("DATABASE_URL", "postgresql://db.example/sessions"),
        ("HOST", "::1"),
        ("PORT", "1"),
        ("LOG_LEVEL", "error"),
        ("DB_MAX_CONNECTIONS", "1"),
        ("DB_ACQUIRE_TIMEOUT_MS", "100"),
        ("DB_STATEMENT_TIMEOUT_MS", "100"),
        ("REQUEST_TIMEOUT_MS", "500"),
    ]);
    assert_eq!(lowest.database.get_host(), "db.example");
    assert_eq!(lowest.address.to_string(), "[::1]:1");
    assert_eq!(lowest.log_level, LogLevel::Error);
    assert_eq!(lowest.max_connections, 1);
    assert_eq!(lowest.acquire_timeout, Duration::from_millis(100));
    assert_eq!(lowest.statement_timeout, Duration::from_millis(100));
    assert_eq!(lowest.request_timeout, Duration::from_millis(500));

    let highest = accept(&[
        ("HOST", "0.0.0.0"),
        ("PORT", "65535"),
        ("LOG_LEVEL", "warn"),
        ("DB_MAX_CONNECTIONS", "16"),
        ("DB_ACQUIRE_TIMEOUT_MS", "2000"),
        ("DB_STATEMENT_TIMEOUT_MS", "3000"),
        ("REQUEST_TIMEOUT_MS", "5000"),
    ]);
    assert_eq!(highest.address.to_string(), "0.0.0.0:65535");
    assert_eq!(highest.log_level, LogLevel::Warn);
    assert_eq!(highest.max_connections, 16);
    assert_eq!(highest.acquire_timeout, Duration::from_millis(2000));
    assert_eq!(highest.statement_timeout, Duration::from_millis(3000));
    assert_eq!(highest.request_timeout, Duration::from_millis(5000));
}

#[test]
fn s15_the_database_url_is_required_and_complete() {
    let absent = Config::from_variables(&Variables::new());
    refuse(absent, "DATABASE_URL", "");

    for url in [
        "",
        "sessions",
        "//user:synthetic-secret@db.example/sessions",
        "mysql://user:synthetic-secret@db.example/sessions",
        "https://user:synthetic-secret@db.example/sessions",
        "postgres:///sessions",
        "postgres://user:synthetic-secret@db.example",
        "postgres://user:synthetic-secret@db.example/",
        "postgres://user:synthetic-secret@db.example:99999/sessions",
        "postgres://user:synthetic-secret@db.example/sessions?sslmode=unknown",
    ] {
        let variables = variables(&[("DATABASE_URL", url)]);
        refuse(Config::from_variables(&variables), "DATABASE_URL", url);
        let migration = MigrationConfig::from_variables(&variables);
        refuse(migration, "DATABASE_URL", url);
    }
}

#[test]
fn s15_invalid_values_are_refused_instead_of_replaced() {
    let integers = [
        ("PORT", "0", "65536"),
        ("DB_MAX_CONNECTIONS", "0", "17"),
        ("DB_ACQUIRE_TIMEOUT_MS", "99", "2001"),
        ("DB_STATEMENT_TIMEOUT_MS", "99", "3001"),
        ("REQUEST_TIMEOUT_MS", "499", "5001"),
    ];
    let not_decimal = [
        "", " ", " 500", "500 ", "+500", "-500", "500.0", "5e2", "0x1F4", "٥٠٠",
    ];
    let too_long = "9".repeat(40);

    for (name, below, above) in integers {
        let invalid = [below, above, too_long.as_str()]
            .into_iter()
            .chain(not_decimal);
        for value in invalid {
            let variables = variables(&[(name, value)]);
            refuse(Config::from_variables(&variables), name, value);
        }
    }
    let not_addresses = [
        "",
        "localhost",
        "db.example",
        "127.0.0.1:80",
        "[::1]",
        "127.1",
        " ::1",
    ];
    for value in not_addresses {
        let variables = variables(&[("HOST", value)]);
        refuse(Config::from_variables(&variables), "HOST", value);
    }
    for value in ["", "debug", "trace", "off", "info,sqlx=debug"] {
        let variables = variables(&[("LOG_LEVEL", value)]);
        refuse(Config::from_variables(&variables), "LOG_LEVEL", value);
        let migration = MigrationConfig::from_variables(&variables);
        refuse(migration, "LOG_LEVEL", value);
    }
}

#[test]
fn s15_a_value_that_is_not_unicode_is_refused() {
    for name in ["DATABASE_URL", "HOST", "PORT", "LOG_LEVEL"] {
        let mut variables = variables(&[]);
        variables.insert(name.into(), OsString::from_vec(vec![0x66, 0xff]));
        refuse(Config::from_variables(&variables), name, "");
    }
}

#[test]
fn s15_each_limit_of_the_database_is_below_the_one_of_the_request() {
    let incompatible = [
        ("DB_ACQUIRE_TIMEOUT_MS", "500", "500"),
        ("DB_ACQUIRE_TIMEOUT_MS", "1999", "1998"),
        ("DB_STATEMENT_TIMEOUT_MS", "500", "500"),
        ("DB_STATEMENT_TIMEOUT_MS", "2999", "2998"),
    ];
    for (name, value, request) in incompatible {
        // The last value of a repeated name prevails.
        let changes = [
            ("DB_ACQUIRE_TIMEOUT_MS", "100"),
            ("DB_STATEMENT_TIMEOUT_MS", "100"),
            ("REQUEST_TIMEOUT_MS", request),
            (name, value),
        ];
        let result = Config::from_variables(&variables(&changes));
        refuse(result, name, value);
    }

    // The defaults of the database also have to fit.
    let result = Config::from_variables(&variables(&[("REQUEST_TIMEOUT_MS", "1000")]));
    refuse(result, "DB_STATEMENT_TIMEOUT_MS", "");

    let config = accept(&[
        ("DB_ACQUIRE_TIMEOUT_MS", "499"),
        ("DB_STATEMENT_TIMEOUT_MS", "499"),
        ("REQUEST_TIMEOUT_MS", "500"),
    ]);
    assert_eq!(config.acquire_timeout, Duration::from_millis(499));
}

#[test]
fn s15_migrating_reads_only_its_own_variables() {
    let variables = variables(&[
        ("LOG_LEVEL", "error"),
        ("PORT", "invalid"),
        ("HOST", "invalid"),
        ("DB_STATEMENT_TIMEOUT_MS", "invalid"),
        ("REQUEST_TIMEOUT_MS", "invalid"),
    ]);

    let Ok(config) = MigrationConfig::from_variables(&variables) else {
        panic!("the variables of the API were read");
    };

    assert_eq!(config.database.get_host(), "db.example");
    assert_eq!(config.database.get_database(), Some("sessions"));
    assert_eq!(config.log_level, LogLevel::Error);
}

#[test]
fn i19_identity_is_off_unless_the_mode_is_synthetic() {
    assert_eq!(accept(&[]).identity, None);
    // Without the mode, its other variables do not matter.
    assert_eq!(accept(&[("VISIT_TTL_MINUTES", "invalid")]).identity, None);

    for (minutes, seconds) in [("1", 60), ("90", 5400), ("1440", 86_400)] {
        let config = accept(&[
            ("IDENTITY_MODE", "synthetic"),
            ("VISIT_TTL_MINUTES", minutes),
        ]);
        let visit_lifetime = Duration::from_secs(seconds);
        assert_eq!(config.identity, Some(IdentityConfig { visit_lifetime }));
    }

    for mode in ["", "real", "Synthetic", "synthetic ", "true"] {
        let variables = variables(&[("IDENTITY_MODE", mode), ("VISIT_TTL_MINUTES", "60")]);
        refuse(Config::from_variables(&variables), "IDENTITY_MODE", mode);
        refuse(
            IssueConfig::from_variables(&variables),
            "IDENTITY_MODE",
            mode,
        );
    }
}

#[test]
fn i19_how_long_a_visit_lasts_has_no_default() {
    let absent = variables(&[("IDENTITY_MODE", "synthetic")]);
    refuse(Config::from_variables(&absent), "VISIT_TTL_MINUTES", "");

    for value in ["", "0", "1441", "-1", "1.5", "60m"] {
        let variables = variables(&[("IDENTITY_MODE", "synthetic"), ("VISIT_TTL_MINUTES", value)]);
        let result = Config::from_variables(&variables);
        refuse(result, "VISIT_TTL_MINUTES", value);
    }
}

#[test]
fn i19_how_long_an_invite_lasts_has_no_default() {
    let absent = variables(&[("IDENTITY_MODE", "synthetic")]);
    let result = IssueConfig::from_variables(&absent);
    refuse(result, "INVITE_TTL_MINUTES", "");

    for value in ["", "0", "10081", "7d"] {
        let variables = variables(&[
            ("IDENTITY_MODE", "synthetic"),
            ("INVITE_TTL_MINUTES", value),
        ]);
        let result = IssueConfig::from_variables(&variables);
        refuse(result, "INVITE_TTL_MINUTES", value);
    }
    for (minutes, seconds) in [("1", 60), ("10080", 604_800)] {
        let variables = variables(&[
            ("IDENTITY_MODE", "synthetic"),
            ("INVITE_TTL_MINUTES", minutes),
        ]);
        let config = IssueConfig::from_variables(&variables);
        let lifetime = config.map(|config| config.invite_lifetime);
        assert_eq!(lifetime, Ok(Duration::from_secs(seconds)));
    }
}

#[test]
fn i18_an_invite_needs_the_mode() {
    let variables = variables(&[("INVITE_TTL_MINUTES", "60")]);

    let result = IssueConfig::from_variables(&variables);

    refuse(result, "IDENTITY_MODE", "");
}
