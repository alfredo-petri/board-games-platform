//! Every response of the contract. None is built elsewhere, so that all have the same headers.

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use identity_core::Visit;
use serde::Serialize;
use session_core::{PawnColor, Session};
use time::OffsetDateTime;

#[derive(Serialize)]
struct Status {
    status: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Visiting<'a> {
    nickname: &'a str,
    expires_at: String,
}

#[derive(Serialize)]
struct Refusal {
    code: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Recorded {
    id: String,
    name: String,
    state: State,
    format_version: i16,
    created_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct State {
    pawn_color: &'static str,
    square: u8,
}

pub fn healthy() -> Response {
    json(StatusCode::OK, Status { status: "ok" })
}

/// Nothing if the contract cannot represent the instant of the session.
pub fn recorded(status: StatusCode, session: Session) -> Option<Response> {
    let recorded = Recorded {
        id: session.id.to_string(),
        name: session.name,
        state: State {
            pawn_color: match session.state.pawn_color {
                PawnColor::Blue => "blue",
                PawnColor::Green => "green",
                PawnColor::Red => "red",
            },
            square: session.state.square,
        },
        format_version: session.format_version,
        created_at: rfc3339(session.created_at_ms)?,
    };
    Some(json(status, recorded))
}

/// Nothing if the contract cannot represent the end of the visit.
pub fn visiting(status: StatusCode, visit: &Visit) -> Option<Response> {
    let visiting = Visiting {
        nickname: visit.nickname.as_str(),
        expires_at: rfc3339(visit.expires_at_ms)?,
    };
    Some(json(status, visiting))
}

pub fn erased() -> Response {
    json(StatusCode::OK, Status { status: "erased" })
}

pub fn session_required() -> Response {
    refusal(StatusCode::UNAUTHORIZED, "session_required")
}

pub fn cross_origin() -> Response {
    refusal(StatusCode::FORBIDDEN, "cross_origin")
}

pub fn account_required() -> Response {
    refusal(StatusCode::FORBIDDEN, "account_required")
}

pub fn content_not_found() -> Response {
    refusal(StatusCode::NOT_FOUND, "content_not_found")
}

pub fn invite_invalid() -> Response {
    refusal(StatusCode::NOT_FOUND, "invite_invalid")
}

pub fn visit_active() -> Response {
    refusal(StatusCode::CONFLICT, "visit_active")
}

pub fn invite_expired() -> Response {
    refusal(StatusCode::GONE, "invite_expired")
}

pub fn invalid_request() -> Response {
    refusal(StatusCode::BAD_REQUEST, "invalid_request")
}

pub fn session_not_found() -> Response {
    refusal(StatusCode::NOT_FOUND, "session_not_found")
}

pub fn route_not_found() -> Response {
    refusal(StatusCode::NOT_FOUND, "route_not_found")
}

pub fn method_not_allowed(allowed: &'static str) -> Response {
    let mut response = refusal(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed");
    let allowed = HeaderValue::from_static(allowed);
    response.headers_mut().insert(header::ALLOW, allowed);
    response
}

pub fn unavailable() -> Response {
    refusal(StatusCode::SERVICE_UNAVAILABLE, "service_unavailable")
}

pub fn internal_error() -> Response {
    refusal(StatusCode::INTERNAL_SERVER_ERROR, "internal_error")
}

fn refusal(status: StatusCode, code: &'static str) -> Response {
    json(status, Refusal { code })
}

fn json(status: StatusCode, body: impl Serialize) -> Response {
    let headers = [(header::CACHE_CONTROL, "no-store")];
    (status, headers, Json(body)).into_response()
}

/// In UTC with three decimal places. The format has only years of four digits.
fn rfc3339(instant_ms: i64) -> Option<String> {
    let instant_ns = i128::from(instant_ms) * 1_000_000;
    let instant = OffsetDateTime::from_unix_timestamp_nanos(instant_ns).ok()?;
    let (year, month, day) = instant.to_calendar_date();
    let (hour, minute, second, ms) = instant.to_hms_milli();
    let month = u8::from(month);
    if !(0..=9999).contains(&year) {
        return None;
    }
    let time = format!("{hour:02}:{minute:02}:{second:02}.{ms:03}");
    Some(format!("{year:04}-{month:02}-{day:02}T{time}Z"))
}
