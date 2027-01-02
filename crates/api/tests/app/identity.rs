use std::ffi::OsString;

use api::config::{Config, Variables};
use identity_core::testing::{NOW_MS, Rows, StoredInvite, StoredVisit};
use serde_json::json;

use crate::support::Reply;
use crate::visits::{
    JSON, PROJECTS, SAME_ORIGIN, TestVisits, VISIT, WITH_SESSION, app, call, cookie, enter, entry,
    with_invite, with_visit,
};

/// 2027-01-01T12:00:00.123Z plus one hour.
const END: &str = "2027-01-01T13:00:00.123Z";

#[tokio::test]
async fn i01_an_invite_and_a_nickname_are_enough_to_start_a_visit() {
    let (visits, invite) = with_invite().await;

    let reply = enter(&app(&visits), &entry('B', 'C')).await;

    assert_eq!(reply.status, 201);
    assert_eq!(reply.body, json!({ "nickname": "Bia", "expiresAt": END }));
    reply.assert_headers();
    // The source draws the seed from the numbers 1 and 2, as in the stored visits of the tests.
    let token = StoredVisit::new(&invite, 'C', "Bia").token().reveal();
    let cookie =
        format!("__Host-visit={token}; Path=/; Max-Age=3600; HttpOnly; Secure; SameSite=Strict",);
    assert_eq!(reply.header("set-cookie"), [cookie]);
}

#[tokio::test]
async fn i02_reading_shows_only_the_nickname_and_the_end() {
    let (visits, visit) = with_visit().await;

    let cookie = cookie(&visit);
    let headers = [("Cookie", cookie.as_str())];
    let reply = call(&app(&visits), ("GET", VISIT), &headers, "").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, json!({ "nickname": "Bia", "expiresAt": END }));
    reply.assert_headers();
    assert_eq!(reply.header("set-cookie"), [""; 0]);
    assert_eq!(visits.calls(), ["read"]);
}

#[tokio::test]
async fn i02_the_cookie_is_found_among_others() {
    let (visits, visit) = with_visit().await;
    let app = app(&visits);
    let ours = cookie(&visit);

    for cookies in [
        format!("theme=dark; {ours}; other=1"),
        format!("visit=AAAA;{ours}"),
        format!("__Host-visitor=AAAA; {ours}"),
    ] {
        let reply = call(&app, ("GET", VISIT), &[("Cookie", cookies.as_str())], "").await;
        assert_eq!(reply.status, 200, "{cookies}");
    }
}

#[tokio::test]
async fn i03_renaming_returns_the_visit_with_the_same_end() {
    let (visits, visit) = with_visit().await;
    let cookie = cookie(&visit);
    let headers = [SAME_ORIGIN, JSON, ("Cookie", cookie.as_str())];

    let body = r#"{"nickname":"Bia Lua"}"#;
    let reply = call(&app(&visits), ("PATCH", VISIT), &headers, body).await;

    assert_eq!(reply.status, 200);
    let expected = json!({ "nickname": "Bia Lua", "expiresAt": END });
    assert_eq!(reply.body, expected);
    reply.assert_headers();
    let rows = visits.rows().visits().await;
    assert_eq!(rows, [(visit.invite, "Bia Lua".to_owned())]);
}

#[tokio::test]
async fn i04_leaving_erases_the_visit_and_its_cookie() {
    let (visits, visit) = with_visit().await;
    let cookie = cookie(&visit);
    let headers = [SAME_ORIGIN, ("Cookie", cookie.as_str())];

    let reply = call(&app(&visits), ("DELETE", VISIT), &headers, "").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, json!({ "status": "erased" }));
    reply.assert_headers();
    let removal = "__Host-visit=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Strict";
    assert_eq!(reply.header("set-cookie"), [removal]);
    assert!(visits.rows().visits().await.is_empty());
}

#[tokio::test]
async fn i05_an_expired_invite_is_named_as_such() {
    let visits = TestVisits::default();
    let invite = StoredInvite {
        expires_at_ms: NOW_MS,
        ..StoredInvite::new(1, 'B')
    };
    visits.rows().put_invite(&invite).await;

    let reply = enter(&app(&visits), &entry('B', 'C')).await;

    reply.assert_error(410, "invite_expired");
    assert_eq!(reply.header("set-cookie"), [""; 0]);
}

#[tokio::test]
async fn i06_unknown_used_and_revoked_invites_get_the_same_answer() {
    let visits = TestVisits::default();
    let used = StoredInvite {
        used: true,
        ..StoredInvite::new(1, 'B')
    };
    let revoked = StoredInvite {
        revoked: true,
        ..StoredInvite::new(2, 'D')
    };
    visits.rows().put_invite(&used).await;
    visits.rows().put_invite(&revoked).await;
    let app = app(&visits);

    let unknown = enter(&app, &entry('Z', 'C')).await;

    unknown.assert_error(404, "invite_invalid");
    assert_eq!(unknown.header("set-cookie"), [""; 0]);
    assert_eq!(enter(&app, &entry('B', 'C')).await, unknown);
    assert_eq!(enter(&app, &entry('D', 'C')).await, unknown);
}

#[tokio::test]
async fn i07_a_repetition_gets_the_same_visit_and_cookie() {
    let (visits, visit) = with_visit().await;
    let body = entry('B', 'C').replace("Bia", "Outra");

    let reply = enter(&app(&visits), &body).await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, json!({ "nickname": "Bia", "expiresAt": END }));
    let cookies = reply.header("set-cookie");
    assert_eq!(cookies.len(), 1);
    let expected = format!("{}; Path=/; Max-Age=3600; ", cookie(&visit));
    assert!(cookies[0].starts_with(&expected), "another cookie");
}

#[tokio::test]
async fn i10_a_browser_with_a_visit_has_to_leave_it_first() {
    let (visits, visit) = with_visit().await;
    visits.rows().put_invite(&StoredInvite::new(2, 'D')).await;
    let cookie = cookie(&visit);
    let headers = [SAME_ORIGIN, JSON, ("Cookie", cookie.as_str())];

    let reply = call(&app(&visits), ("POST", VISIT), &headers, &entry('D', 'E')).await;

    reply.assert_error(409, "visit_active");
    assert_eq!(reply.header("set-cookie"), [""; 0]);
}

/// Every way of not having an active visit, each in a storage that also has the visit of Bia.
async fn without_a_visit() -> Vec<(&'static str, TestVisits, Vec<String>)> {
    let mut cases = Vec::new();
    let (_, bia) = with_visit().await;
    let valid = cookie(&bia);
    let secret = bia.token().reveal();
    let malformed = [
        ("absent", vec![]),
        ("empty", vec!["__Host-visit=".to_owned()]),
        ("short", vec!["__Host-visit=AAAA".to_owned()]),
        ("padded", vec![format!("{valid}=")]),
        ("quoted", vec![format!("__Host-visit=\"{secret}\"")]),
        ("another name", vec![format!("visit={secret}")]),
        ("repeated", vec![format!("{valid}; {valid}")]),
        ("in two headers", vec![valid.clone(), valid]),
        ("forged", vec![format!("__Host-visit={}", "A".repeat(43))]),
    ];
    for (name, cookies) in malformed {
        cases.push((name, with_visit().await.0, cookies));
    }
    for (name, expires_at_ms, revoked) in [
        ("expired", NOW_MS, false),
        ("revoked", NOW_MS + 1000, true),
        ("expired and revoked", NOW_MS, true),
    ] {
        let (visits, _) = with_visit().await;
        let invite = StoredInvite::new(2, 'D');
        let ended = StoredVisit {
            expires_at_ms,
            revoked,
            ..StoredVisit::new(&invite, 'E', "Caio")
        };
        visits.rows().put_both(&invite, &ended).await;
        cases.push((name, visits, vec![cookie(&ended)]));
    }
    cases
}

#[tokio::test]
async fn i13_the_reason_for_not_having_a_visit_is_never_revealed() {
    for (method, path, body) in WITH_SESSION {
        let mut answers: Vec<(&str, Reply)> = Vec::new();
        for (reason, visits, cookies) in without_a_visit().await {
            let mut headers = vec![SAME_ORIGIN, JSON];
            headers.extend(cookies.iter().map(|cookie| ("Cookie", cookie.as_str())));

            let reply = call(&app(&visits), (method, path), &headers, body).await;

            reply.assert_error(401, "session_required");
            assert_eq!(reply.header("set-cookie"), [""; 0], "{method} {reason}");
            answers.push((reason, reply));
        }
        let (_, first) = &answers[0];
        for (reason, reply) in &answers {
            assert_eq!(reply, first, "{method} {path}: {reason}");
        }
    }
}

#[tokio::test]
async fn i14_a_session_changes_only_its_own_visit() {
    let (visits, bia) = with_visit().await;
    let invite = StoredInvite::new(2, 'D');
    let caio = StoredVisit::new(&invite, 'E', "Caio");
    visits.rows().put_both(&invite, &caio).await;
    let app = app(&visits);
    let cookie = cookie(&caio);
    let headers = [SAME_ORIGIN, JSON, ("Cookie", cookie.as_str())];

    let found = call(&app, ("GET", VISIT), &headers, "").await;
    assert_eq!(found.body["nickname"], "Caio");
    let body = r#"{"nickname":"Lua"}"#;
    call(&app, ("PATCH", VISIT), &headers, body).await;
    let rows = visits.rows().visits().await;
    let bias = (bia.invite, "Bia".to_owned());
    assert_eq!(rows, [bias.clone(), (invite.id, "Lua".to_owned())]);
    call(&app, ("DELETE", VISIT), &headers, "").await;
    assert_eq!(visits.rows().visits().await, [bias]);
}

#[tokio::test]
async fn i15_a_visit_may_not_create_a_project() {
    let (visits, visit) = with_visit().await;
    let cookie = cookie(&visit);
    let headers = [SAME_ORIGIN, ("Cookie", cookie.as_str())];

    let reply = call(&app(&visits), ("POST", PROJECTS), &headers, "").await;

    reply.assert_error(403, "account_required");
    assert_eq!(visits.calls(), ["read"]);
}

#[tokio::test]
async fn i16_a_write_needs_the_browser_to_declare_the_same_origin() {
    let site = "Sec-Fetch-Site";
    let cases: [&[(&str, &str)]; 8] = [
        &[],
        &[(site, "")],
        &[(site, "cross-site")],
        &[(site, "same-site")],
        &[(site, "none")],
        &[(site, "Same-Origin")],
        &[(site, "same-origin, same-origin")],
        &[SAME_ORIGIN, SAME_ORIGIN],
    ];
    let correction = r#"{"nickname":"Bia Lua"}"#;
    let entry = entry('D', 'E');
    for (method, path, body) in [
        ("POST", VISIT, entry.as_str()),
        ("PATCH", VISIT, correction),
        ("DELETE", VISIT, ""),
        ("POST", PROJECTS, ""),
    ] {
        for sites in cases {
            let (visits, visit) = with_visit().await;
            let cookie = cookie(&visit);
            // An origin that matches the host does not replace the declaration.
            let mut headers = vec![("Origin", "http://localhost"), ("Host", "localhost"), JSON];
            headers.push(("Cookie", cookie.as_str()));
            headers.extend(sites);

            let reply = call(&app(&visits), (method, path), &headers, body).await;

            reply.assert_error(403, "cross_origin");
            assert_eq!(visits.calls(), [""; 0], "{method} {sites:?}");
        }
    }
}

#[tokio::test]
async fn i16_the_origin_is_decided_before_the_session_and_the_body() {
    let app = app(&TestVisits::default());

    for (method, path) in [("POST", VISIT), ("PATCH", VISIT), ("POST", PROJECTS)] {
        let reply = call(&app, (method, path), &[], "not JSON").await;
        reply.assert_error(403, "cross_origin");
    }
    // And the session before the body.
    let reply = call(&app, ("PATCH", VISIT), &[SAME_ORIGIN], "not JSON").await;
    reply.assert_error(401, "session_required");
}

#[tokio::test]
async fn i17_an_entry_outside_the_contract_never_reaches_the_storage() {
    let valid = entry('B', 'C');
    let secret = format!("B{}", "A".repeat(42));
    let changed = |from: &str, to: &str| {
        assert!(valid.contains(from), "{from}");
        valid.replace(from, to)
    };
    let long_name = format!(r#""nickname":"{}""#, "a".repeat(31));
    let cases = [
        String::new(),
        "null".to_owned(),
        "{}".to_owned(),
        valid[..valid.len() - 1].to_owned(),
        format!("{valid}{valid}"),
        // The values in the order of the fields, which Serde would accept.
        format!(r#"["{secret}","{secret}","Bia"]"#),
        changed(r#","nickname":"Bia""#, ""),
        changed("}", r#","role":"author"}"#),
        changed("}", r#","nickname":"Caio"}"#),
        changed(r#""nickname":"Bia""#, r#""nickname":1"#),
        changed(r#""nickname":"Bia""#, r#""nickname":null"#),
        changed(r#""nickname":"Bia""#, r#""nickname":"""#),
        changed(r#""nickname":"Bia""#, r#""nickname":" Bia""#),
        changed(r#""nickname":"Bia""#, r#""nickname":"Bi\u202ea""#),
        changed(r#""nickname":"Bia""#, &long_name),
        changed(&secret, "AAAA"),
        changed(&secret, &format!("{secret}=")),
        changed(&secret, &format!("B{}B", "A".repeat(41))),
        // Valid, but longer than the limit.
        changed("}", &format!("{}}}", " ".repeat(1024))),
    ];
    let (visits, _) = with_invite().await;
    let app = app(&visits);

    for body in cases {
        let reply = enter(&app, &body).await;
        assert_eq!(reply.status, 400, "{body}");
        reply.assert_error(400, "invalid_request");
    }
    let text = ("Content-Type", "text/plain");
    let cases: [&[(&str, &str)]; 3] = [&[], &[text], &[JSON, JSON]];
    for types in cases {
        let mut headers = vec![SAME_ORIGIN];
        headers.extend(types);
        let reply = call(&app, ("POST", VISIT), &headers, &valid).await;
        reply.assert_error(400, "invalid_request");
    }
    assert_eq!(visits.calls(), [""; 0]);
}

#[tokio::test]
async fn i17_the_longest_valid_entry_is_accepted() {
    let (visits, _) = with_invite().await;
    let valid = entry('B', 'C');
    let padding = " ".repeat(1024 - valid.len());

    let reply = enter(&app(&visits), &format!("{valid}{padding}")).await;

    assert_eq!(reply.status, 201);
}

#[tokio::test]
async fn i17_a_correction_outside_the_contract_never_reaches_the_storage() {
    let (visits, visit) = with_visit().await;
    let app = app(&visits);
    let cookie = cookie(&visit);
    let headers = [SAME_ORIGIN, JSON, ("Cookie", cookie.as_str())];

    for body in [
        "",
        "{}",
        r#"["Bia"]"#,
        r#"{"nickname":"Bia "}"#,
        r#"{"nickname":"Bia","expiresAt":"2030-01-01T00:00:00.000Z"}"#,
    ] {
        let reply = call(&app, ("PATCH", VISIT), &headers, body).await;
        reply.assert_error(400, "invalid_request");
    }
    assert_eq!(visits.calls(), [""; 0]);
}

/// The whole API as the configuration composes it. Nothing listens at its database.
fn composed(changes: &[(&str, &str)]) -> axum::Router {
    let url = "postgres://user@127.0.0.1:1/visits";
    let mut variables = Variables::from([("DATABASE_URL".into(), OsString::from(url))]);
    for (name, value) in changes {
        variables.insert(name.into(), value.into());
    }
    match Config::from_variables(&variables) {
        Ok(config) => api::app(&config),
        Err(error) => panic!("{error:?}"),
    }
}

#[tokio::test]
async fn i18_without_the_mode_the_routes_do_not_exist() {
    let app = composed(&[("VISIT_TTL_MINUTES", "60")]);

    for (method, path) in [
        ("GET", VISIT),
        ("POST", VISIT),
        ("PUT", VISIT),
        ("POST", PROJECTS),
    ] {
        let reply = call(&app, (method, path), &[SAME_ORIGIN], "").await;
        reply.assert_error(404, "route_not_found");
    }
}

#[tokio::test]
async fn i18_with_the_mode_the_other_routes_stay_the_same() {
    let app = composed(&[("IDENTITY_MODE", "synthetic"), ("VISIT_TTL_MINUTES", "60")]);

    let visit = call(&app, ("GET", VISIT), &[], "").await;
    visit.assert_error(401, "session_required");
    let live = call(&app, ("GET", "/health/live"), &[], "").await;
    assert_eq!(live.status, 200);
    let example = call(&app, ("GET", "/api/v1/example-session"), &[], "").await;
    example.assert_error(400, "invalid_request");
    let unknown = call(&app, ("GET", "/api/v1/visits"), &[], "").await;
    unknown.assert_error(404, "route_not_found");
}
