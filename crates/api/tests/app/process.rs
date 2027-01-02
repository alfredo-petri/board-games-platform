use std::net::SocketAddr;
use std::time::Duration;

use serde_json::json;
use tokio::net::TcpListener;
use tokio::time::{Instant, sleep};

use crate::client;
use crate::program::{command, finish};
use crate::support::READY;

/// A port without a listener. Another process could take it, which would fail the test.
async fn free_address() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("find a port");
    listener.local_addr().expect("read the address")
}

#[tokio::test]
async fn s15_an_invalid_configuration_ends_the_process_before_it_listens() {
    // The port is taken, so a process that tried to listen would complain about it instead.
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("take a port");
    let address = listener.local_addr().expect("read the address");
    let port = address.port().to_string();
    let port = port.as_str();
    let url = "postgres://user:synthetic-secret@127.0.0.1:1/sessions";
    let other_database = "mysql://user:synthetic-secret@127.0.0.1/sessions";
    let cases = [
        ("DATABASE_URL", other_database),
        ("HOST", "synthetic-host"),
        ("LOG_LEVEL", "synthetic-level"),
        ("DB_MAX_CONNECTIONS", "1700"),
        ("DB_STATEMENT_TIMEOUT_MS", "4999"),
    ];

    for (name, value) in cases {
        // The last value of a repeated name prevails.
        let variables = [("DATABASE_URL", url), ("PORT", port), (name, value)];
        let (succeeded, written) = finish("serve", &variables).await;

        assert!(!succeeded, "{name} was accepted");
        assert!(written.contains("category=configuration"), "{written}");
        assert!(written.contains(name), "{name} is not in: {written}");
        assert!(!written.contains(value), "{name} shows: {written}");
        assert!(!written.contains("synthetic-secret"), "{written}");
    }
}

#[tokio::test]
async fn s15_a_migration_that_fails_ends_with_an_error() {
    let database = free_address().await;
    let url = format!("postgres://user:synthetic-secret@{database}/sessions");

    let (succeeded, written) = finish("migrate", &[("DATABASE_URL", url.as_str())]).await;
    assert!(!succeeded, "an unreachable database was migrated");
    assert!(written.contains("category="), "{written}");
    assert!(!written.contains("synthetic-secret"), "{written}");
    assert!(!written.contains(&database.to_string()), "{written}");

    let (succeeded, written) = finish("migrate", &[]).await;
    assert!(!succeeded, "no database was migrated");
    assert!(written.contains("DATABASE_URL"), "{written}");
}

#[tokio::test]
async fn s09_the_process_serves_even_if_the_database_is_unreachable() {
    let address = free_address().await;
    let database = free_address().await;
    let port = address.port().to_string();
    let url = format!("postgres://user:synthetic-secret@{database}/sessions");
    let variables = [("DATABASE_URL", url.as_str()), ("PORT", port.as_str())];
    let process = command("serve", &variables).spawn();
    let mut process = process.expect("run the binary");

    let limit = Instant::now() + Duration::from_secs(10);
    let live = loop {
        if let Ok(reply) = client::request(address, "GET", "/health/live", None).await {
            break reply;
        }
        let ended = process.try_wait().expect("read the state of the process");
        assert!(ended.is_none(), "the process ended before it listened");
        assert!(Instant::now() < limit, "the process did not listen");
        sleep(Duration::from_millis(20)).await;
    };
    let ready = client::request(address, "GET", READY, None).await;
    process.kill().await.expect("stop the process");

    assert_eq!((live.status, live.body), (200, json!({ "status": "ok" })));
    let ready = ready.expect("the process answers");
    assert_eq!(ready.status, 503);
    assert_eq!(ready.body, json!({ "code": "service_unavailable" }));
}

/// The arguments, the variables and what the error has to name.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);

#[tokio::test]
async fn i19_a_command_that_cannot_run_names_the_variable_and_never_the_value() {
    let url = "postgres://user:synthetic-secret@127.0.0.1:1/visits";
    let database = ("DATABASE_URL", url);
    let mode = ("IDENTITY_MODE", "synthetic");
    let cases: [Case; 8] = [
        (
            "access issue",
            &[("INVITE_TTL_MINUTES", "60")],
            "IDENTITY_MODE",
        ),
        ("access issue", &[mode], "INVITE_TTL_MINUTES"),
        ("access revoke synthetic-id", &[], "variable=id"),
        ("access revoke", &[], "variable=command"),
        ("access", &[], "variable=command"),
        ("access purge synthetic-id", &[], "variable=command"),
        ("serve", &[mode], "VISIT_TTL_MINUTES"),
        (
            "serve",
            &[("IDENTITY_MODE", "synthetic-x")],
            "IDENTITY_MODE",
        ),
    ];

    for (arguments, changes, named) in cases {
        let mut variables = vec![database];
        variables.extend(changes);
        let (succeeded, written) = finish(arguments, &variables).await;

        assert!(!succeeded, "{arguments} was accepted");
        assert!(written.contains("category=configuration"), "{written}");
        assert!(written.contains(named), "{named} is not in: {written}");
        for value in ["synthetic-id", "synthetic-x", "synthetic-secret"] {
            assert!(!written.contains(value), "{arguments} shows: {written}");
        }
    }
}

#[tokio::test]
async fn i22_a_command_without_a_database_fails_with_only_a_category() {
    let database = free_address().await;
    let url = format!("postgres://user:synthetic-secret@{database}/visits");
    let variables = [
        ("DATABASE_URL", url.as_str()),
        ("IDENTITY_MODE", "synthetic"),
        ("INVITE_TTL_MINUTES", "60"),
    ];

    for arguments in [
        "access issue",
        "access revoke 00000000-0000-4000-8000-000000000001",
        "access purge",
    ] {
        let (succeeded, written) = finish(arguments, &variables).await;

        assert!(!succeeded, "{arguments} succeeded");
        assert!(written.contains("category=connection"), "{written}");
        assert_eq!(written.lines().count(), 1, "{written}");
        assert!(!written.contains(&database.to_string()), "{written}");
        assert!(!written.contains("entrar"), "an invite was shown");
    }
}
