use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use api::config::LogLevel;
use identity_core::testing::{Rows, StoredInvite, StoredVisit};
use serde_json::{Value, json};
use session_postgres::testing::TestDatabase;
use session_postgres::{Limits, PostgresStore, migrator};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::logs::Logs;
use crate::program::finish;
use crate::server::{Api, DEFAULTS, LIVE, READY};

const VISIT: &str = "/api/v1/visit";
/// Far beyond the real clock that these tests use.
const DISTANT_MS: i64 = 4_102_444_800_000;

struct Answer {
    status: u16,
    cookie: Option<String>,
    body: Value,
}

/// Sends a request as a page of the same origin does.
async fn call(address: SocketAddr, method: &str, cookie: &str, body: &str) -> io::Result<Answer> {
    let mut stream = TcpStream::connect(address).await?;
    let request = format!(
        "{method} {VISIT} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\
         Sec-Fetch-Site: same-origin\r\nContent-Type: application/json\r\n\
         Cookie: {cookie}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len(),
    );
    stream.write_all(request.as_bytes()).await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    let (head, body) = response.split_once("\r\n\r\n").unwrap_or_default();
    let status = head.split(' ').nth(1).and_then(|code| code.parse().ok());
    let fields = head.lines().filter_map(|line| line.split_once(": "));
    let mut cookies = fields.filter(|(name, _)| name.eq_ignore_ascii_case("set-cookie"));
    let cookie = cookies
        .next()
        .and_then(|(_, value)| value.split(';').next());
    Ok(Answer {
        status: status.ok_or(io::ErrorKind::InvalidData)?,
        cookie: cookie.map(str::to_owned),
        body: serde_json::from_str(body).unwrap_or_default(),
    })
}

/// Access to the rows, apart from the API under test.
fn rows(database: &TestDatabase) -> PostgresStore {
    let limits = Limits {
        max_connections: 1,
        acquire_timeout: Duration::from_secs(2),
        statement_timeout: Duration::from_secs(3),
    };
    PostgresStore::new(database.options(), limits, migrator())
}

/// The active visit of "Bia", which the real clock does not end.
async fn place_visit(database: &TestDatabase) -> (StoredInvite, StoredVisit) {
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit {
        expires_at_ms: DISTANT_MS,
        ..StoredVisit::new(&invite, 'C', "Bia")
    };
    rows(database).put_both(&invite, &visit).await;
    (invite, visit)
}

fn cookie(visit: &StoredVisit) -> String {
    format!("__Host-visit={}", visit.token().reveal())
}

async fn command(database: &TestDatabase, arguments: &str) -> (bool, String) {
    let url = database.url();
    let variables = [
        ("DATABASE_URL", url.as_str()),
        ("IDENTITY_MODE", "synthetic"),
        ("INVITE_TTL_MINUTES", "60"),
    ];
    finish(arguments, &variables).await
}

#[tokio::test]
async fn i01_an_entry_over_http_is_stored() {
    let database = TestDatabase::migrated().await;
    let invite = StoredInvite {
        expires_at_ms: DISTANT_MS,
        ..StoredInvite::new(1, 'B')
    };
    rows(&database).put_invite(&invite).await;
    let api = Api::start_with_visits(database.options(), DEFAULTS).await;
    let zeros = "A".repeat(42);
    let body = json!({
        "invite": format!("B{zeros}"),
        "attempt": format!("C{zeros}"),
        "nickname": "Bia",
    });

    let entered = call(api.address, "POST", "", &body.to_string()).await;

    let entered = entered.expect("the API answers");
    assert_eq!(entered.status, 201);
    let stored = rows(&database).visits().await;
    assert_eq!(stored, [(invite.id, "Bia".to_owned())]);
    let cookie = entered.cookie.expect("the entry has a cookie");
    let found = call(api.address, "GET", &cookie, "").await;
    let found = found.expect("the API answers");
    assert_eq!((found.status, found.body), (200, entered.body));
}

#[tokio::test]
async fn i02_a_visit_survives_the_restart_of_the_api() {
    let database = TestDatabase::migrated().await;
    let (_, visit) = place_visit(&database).await;

    for _ in 0..2 {
        let api = Api::start_with_visits(database.options(), DEFAULTS).await;
        let found = call(api.address, "GET", &cookie(&visit), "").await;
        let found = found.expect("the API answers");
        assert_eq!(found.status, 200);
        assert_eq!(found.body["nickname"], "Bia");
    }
}

#[tokio::test]
async fn i03_a_correction_over_http_is_stored() {
    let database = TestDatabase::migrated().await;
    let (invite, visit) = place_visit(&database).await;
    let api = Api::start_with_visits(database.options(), DEFAULTS).await;

    let body = r#"{"nickname":"Lua"}"#;
    let renamed = call(api.address, "PATCH", &cookie(&visit), body).await;

    assert_eq!(renamed.expect("the API answers").status, 200);
    let stored = rows(&database).visits().await;
    assert_eq!(stored, [(invite.id, "Lua".to_owned())]);
}

#[tokio::test]
async fn i04_leaving_over_http_erases_the_row() {
    let database = TestDatabase::migrated().await;
    let (_, visit) = place_visit(&database).await;
    let api = Api::start_with_visits(database.options(), DEFAULTS).await;

    let erased = call(api.address, "DELETE", &cookie(&visit), "").await;

    assert_eq!(erased.expect("the API answers").status, 200);
    assert!(rows(&database).visits().await.is_empty());
    let found = call(api.address, "GET", &cookie(&visit), "").await;
    assert_eq!(found.expect("the API answers").status, 401);
}

#[tokio::test]
async fn i12_revoking_by_command_ends_the_access_of_an_open_page() {
    let database = TestDatabase::migrated().await;
    let (invite, visit) = place_visit(&database).await;
    let arguments = format!("access revoke {}", invite.id);

    // Repeating it is harmless.
    for _ in 0..2 {
        let (succeeded, written) = command(&database, &arguments).await;
        assert!(succeeded, "{written}");
        assert_eq!(written, "");
    }

    let api = Api::start_with_visits(database.options(), DEFAULTS).await;
    let found = call(api.address, "GET", &cookie(&visit), "").await;
    let found = found.expect("the API answers");
    assert_eq!(found.status, 401);
    assert_eq!(found.body, json!({ "code": "session_required" }));
}

#[tokio::test]
async fn i18_the_closed_mode_keeps_the_rest_and_lets_the_pilot_be_ended() {
    let database = TestDatabase::migrated().await;
    let (invite, _) = place_visit(&database).await;
    let url = database.url();
    let variables = [("DATABASE_URL", url.as_str())];

    for arguments in [
        format!("access revoke {}", invite.id),
        "access purge".to_owned(),
    ] {
        let (succeeded, written) = finish(&arguments, &variables).await;
        assert!(succeeded, "{arguments}: {written}");
    }

    assert!(rows(&database).invites().await.is_empty());
    let api = Api::start(database.options(), DEFAULTS).await;
    assert_eq!(api.status(READY).await, 200);
    assert_eq!(api.status(LIVE).await, 200);
    assert_eq!(api.status(VISIT).await, 404);
}

#[tokio::test]
async fn i20_an_invite_is_shown_once_and_only_its_digest_is_stored() {
    let database = TestDatabase::migrated().await;

    let (succeeded, written) = command(&database, "access issue").await;

    assert!(succeeded, "{written}");
    let lines: Vec<&str> = written.lines().collect();
    let [id, path] = lines[..] else {
        panic!("expected two lines, got {}", lines.len());
    };
    let id = id.strip_prefix("id=").expect("the id of the invite");
    let secret = path.strip_prefix("path=/entrar#").expect("the path");
    assert_eq!(secret.len(), 43);
    let stored = database
        .text("SELECT string_agg(invite::text, ' ') FROM access_invites invite")
        .await;
    assert!(stored.contains(id), "another invite was stored");
    assert!(!stored.contains(secret), "the secret was stored");
    let minutes = database
        .number(
            "SELECT round(extract(epoch FROM expires_at - now()) / 60)::bigint
             FROM access_invites",
        )
        .await;
    assert_eq!(minutes, 60, "the configuration sets how long it lasts");

    let api = Api::start_with_visits(database.options(), DEFAULTS).await;
    let attempt = "A".repeat(43);
    let body = json!({ "invite": secret, "attempt": attempt, "nickname": "Bia" });
    let entered = call(api.address, "POST", "", &body.to_string()).await;
    assert_eq!(entered.expect("the API answers").status, 201);
}

#[tokio::test]
async fn i20_only_an_existing_invite_can_be_revoked() {
    let database = TestDatabase::migrated().await;
    let id = "00000000-0000-4000-8000-000000000009";

    let (succeeded, written) = command(&database, &format!("access revoke {id}")).await;

    assert!(!succeeded, "an unknown invite was revoked");
    assert!(written.contains("variable=id"), "{written}");
    assert!(!written.contains(id), "{written}");
}

#[tokio::test]
async fn i20_purging_shows_only_how_much_it_removed() {
    let database = TestDatabase::migrated().await;
    place_visit(&database).await;
    let expired = StoredInvite::new(2, 'D');
    let visit = StoredVisit {
        expires_at_ms: 1,
        ..StoredVisit::new(&expired, 'E', "Caio")
    };
    rows(&database).put_both(&expired, &visit).await;

    let (succeeded, written) = command(&database, "access purge").await;

    assert!(succeeded, "{written}");
    assert_eq!(written, "visits=1\ninvites=1\n");
    assert_eq!(rows(&database).visits().await.len(), 1);
}

#[tokio::test]
async fn i21_i22_an_error_of_the_driver_shows_only_its_category() {
    let database = TestDatabase::migrated().await;
    let (_, visit) = place_visit(&database).await;
    database
        .run("ALTER TABLE visits ADD CONSTRAINT synthetic_marker CHECK (nickname <> 'Lua')")
        .await;
    let (logs, _guard) = Logs::capture(LogLevel::Info);
    let api = Api::start_with_visits(database.options(), DEFAULTS).await;

    let body = r#"{"nickname":"Lua"}"#;
    let renamed = call(api.address, "PATCH", &cookie(&visit), body).await;

    let renamed = renamed.expect("the API answers");
    assert_eq!(renamed.status, 500);
    assert_eq!(renamed.body, json!({ "code": "internal_error" }));
    assert_eq!(logs.categories(), ["internal"]);
}
