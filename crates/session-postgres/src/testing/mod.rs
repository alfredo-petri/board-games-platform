//! Test support: a disposable database per test and the means to observe and hold its statements.
//!
//! The schema the tests rely on is part of the specification of the initial migration: the table
//! `example_sessions` with the columns `id`, `reference_digest`, `name`, `state`,
//! `format_version` and `created_at`, and the constraint `example_sessions_reference_digest_key`.

mod barrier;
mod database;
mod rows;
mod wait;

pub use self::barrier::Barrier;
pub use self::database::{TestDatabase, insert_session};
pub use self::rows::{insert_invite, insert_visit};
pub use self::wait::{eventually, wait_for_locks, waits_for_the_holder};

/// Statements that make the history of migrations differ from the embedded one.
pub const DIVERGENT_HISTORIES: [(&str, &str); 4] = [
    (
        "missing version",
        "DELETE FROM _sqlx_migrations
         WHERE version = (SELECT min(version) FROM _sqlx_migrations)",
    ),
    (
        "incomplete version",
        "UPDATE _sqlx_migrations SET success = false
         WHERE version = (SELECT min(version) FROM _sqlx_migrations)",
    ),
    (
        "altered checksum",
        "UPDATE _sqlx_migrations SET checksum = '\\x00'
         WHERE version = (SELECT min(version) FROM _sqlx_migrations)",
    ),
    (
        "unknown version",
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (99999999, 'unknown', true, '\\x00', 0)",
    ),
];
