//! The routes of pilot visits. They exist only while the identity mode is on.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::post;
use identity_core::{
    Action, Entrance, EntryRequest, Nickname, Person, Refusal, Secret, Visit, VisitStore,
    authorize, enter_pilot, erase_visit, read_visit, rename_visitor,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use session_core::{Source, StoreError};
use tokio::time::timeout;

use crate::diagnostics::{Category, report};
use crate::replies;
use crate::routes::{expired, guard, invalid_request, only, refusal};

/// The prefix makes browsers refuse it without `Secure`, with `Domain` or with another path.
const COOKIE: &str = "__Host-visit";
const COOKIE_ATTRIBUTES: &str = "HttpOnly; Secure; SameSite=Strict";
/// The browser sets it, and a page cannot change it.
const FETCH_SITE: &str = "Sec-Fetch-Site";
/// The most bytes in the body of a request.
const LONGEST_BODY: usize = 1024;

struct Visits<S, G> {
    store: S,
    source: G,
    /// The absolute limit of each response.
    deadline: Duration,
    lifetime_ms: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryBody {
    invite: String,
    attempt: String,
    nickname: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CorrectionBody {
    nickname: String,
}

/// The routes of visits, without a fallback. A visit lasts this long from the entry.
pub fn identity_router<S, G>(store: S, source: G, deadline: Duration, lifetime: Duration) -> Router
where
    S: VisitStore,
    G: Source,
{
    let visits = Arc::new(Visits {
        store,
        source,
        deadline,
        lifetime_ms: i64::try_from(lifetime.as_millis()).unwrap_or(i64::MAX),
    });
    let visit = post(enter::<S, G>)
        .get(read::<S, G>)
        .patch(rename::<S, G>)
        .delete(leave::<S, G>);
    let projects = post(create_project::<S, G>);
    Router::new()
        .route("/api/v1/visit", only(visit, "DELETE, GET, PATCH, POST"))
        .route("/api/v1/trial-projects", only(projects, "POST"))
        .with_state(visits)
}

async fn enter<S, G>(State(visits): State<Arc<Visits<S, G>>>, request: Request) -> Response
where
    S: VisitStore,
    G: Source,
{
    within(visits.deadline, async {
        let (parts, body) = request.into_parts();
        if !is_same_origin(&parts.headers) {
            return refused(replies::cross_origin());
        }
        let Some(request) = entry_request(&parts.headers, body).await else {
            return invalid_request();
        };
        let entering = enter_pilot(&visits.store, &visits.source, visits.lifetime_ms, request);
        match guard(entering).await {
            Ok(Entrance::Entered {
                visit,
                token,
                created,
            }) => {
                let status = if created {
                    StatusCode::CREATED
                } else {
                    StatusCode::OK
                };
                let left_ms = visit.expires_at_ms - visits.source.now_ms();
                // A cookie without time left would be removed instead of stored.
                let cookie = cookie(&token.reveal(), (left_ms / 1000).max(1));
                with_cookie(visiting(status, &visit), &cookie)
            }
            Ok(Entrance::InviteInvalid) => refused(replies::invite_invalid()),
            Ok(Entrance::InviteExpired) => refused(replies::invite_expired()),
            Ok(Entrance::VisitActive) => refused(replies::visit_active()),
            Err(error) => failed(error),
        }
    })
    .await
}

async fn read<S, G>(State(visits): State<Arc<Visits<S, G>>>, headers: HeaderMap) -> Response
where
    S: VisitStore,
    G: Source,
{
    within(visits.deadline, async {
        let Some(token) = session(&headers) else {
            return refused(replies::session_required());
        };
        let reading = read_visit(&visits.store, &visits.source, &token);
        match guard(reading).await {
            Ok(Some(visit)) => visiting(StatusCode::OK, &visit),
            Ok(None) => refused(replies::session_required()),
            Err(error) => failed(error),
        }
    })
    .await
}

async fn rename<S, G>(State(visits): State<Arc<Visits<S, G>>>, request: Request) -> Response
where
    S: VisitStore,
    G: Source,
{
    within(visits.deadline, async {
        let (parts, body) = request.into_parts();
        if !is_same_origin(&parts.headers) {
            return refused(replies::cross_origin());
        }
        let Some(token) = session(&parts.headers) else {
            return refused(replies::session_required());
        };
        let correction = read_json::<CorrectionBody>(&parts.headers, body).await;
        let nickname = correction.and_then(|correction| correction.nickname.parse().ok());
        let Some(nickname) = nickname else {
            return invalid_request();
        };
        let renaming = rename_visitor(&visits.store, &visits.source, &token, nickname);
        match guard(renaming).await {
            Ok(Some(visit)) => visiting(StatusCode::OK, &visit),
            Ok(None) => refused(replies::session_required()),
            Err(error) => failed(error),
        }
    })
    .await
}

async fn leave<S, G>(State(visits): State<Arc<Visits<S, G>>>, headers: HeaderMap) -> Response
where
    S: VisitStore,
    G: Source,
{
    within(visits.deadline, async {
        if !is_same_origin(&headers) {
            return refused(replies::cross_origin());
        }
        let Some(token) = session(&headers) else {
            return refused(replies::session_required());
        };
        let erasing = erase_visit(&visits.store, &visits.source, &token);
        match guard(erasing).await {
            Ok(true) => with_cookie(replies::erased(), &cookie("", 0)),
            Ok(false) => refused(replies::session_required()),
            Err(error) => failed(error),
        }
    })
    .await
}

/// Proves that a visit cannot create. There is nothing to create before accounts exist.
async fn create_project<S, G>(
    State(visits): State<Arc<Visits<S, G>>>,
    headers: HeaderMap,
) -> Response
where
    S: VisitStore,
    G: Source,
{
    within(visits.deadline, async {
        if !is_same_origin(&headers) {
            return refused(replies::cross_origin());
        }
        let Some(token) = session(&headers) else {
            return refused(replies::session_required());
        };
        let reading = read_visit(&visits.store, &visits.source, &token);
        match guard(reading).await {
            Ok(Some(_)) => {}
            Ok(None) => return refused(replies::session_required()),
            Err(error) => return failed(error),
        }
        match authorize(Person::Visitor, Action::CreateProject) {
            Err(Refusal::AccountRequired) => refused(replies::account_required()),
            Err(Refusal::NotFound) => refused(replies::content_not_found()),
            Ok(()) => failed(StoreError::Internal),
        }
    })
    .await
}

async fn within(limit: Duration, work: impl Future<Output = Response>) -> Response {
    timeout(limit, work).await.unwrap_or_else(|_| expired())
}

/// Whether the browser declares, exactly once, that a page of this origin sent the request.
fn is_same_origin(headers: &HeaderMap) -> bool {
    let mut sites = headers.get_all(FETCH_SITE).iter();
    sites.next().is_some_and(|site| site == "same-origin") && sites.next().is_none()
}

/// The token of the only cookie with the name of the session, if it is well formed.
fn session(headers: &HeaderMap) -> Option<Secret> {
    let cookies = headers.get_all(header::COOKIE).iter();
    let mut values = cookies
        .filter_map(|cookies| cookies.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .filter_map(|(name, value)| (name == COOKIE).then_some(value));
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    value.parse().ok()
}

async fn entry_request(headers: &HeaderMap, body: Body) -> Option<EntryRequest> {
    let body: EntryBody = read_json(headers, body).await?;
    let nickname: Nickname = body.nickname.parse().ok()?;
    Some(EntryRequest {
        invite: body.invite.parse().ok()?,
        attempt: body.attempt.parse().ok()?,
        nickname,
        current: session(headers),
    })
}

/// Nothing unless the body is a short JSON object with exactly the expected fields.
async fn read_json<T: DeserializeOwned>(headers: &HeaderMap, body: Body) -> Option<T> {
    let mut types = headers.get_all(header::CONTENT_TYPE).iter();
    if types.next()? != "application/json" || types.next().is_some() {
        return None;
    }
    let bytes = to_bytes(body, LONGEST_BODY).await.ok()?;
    // Serde would also accept a list with the values in the order of the fields.
    if !bytes.trim_ascii_start().starts_with(b"{") {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn cookie(value: &str, seconds: i64) -> String {
    format!("{COOKIE}={value}; Path=/; Max-Age={seconds}; {COOKIE_ATTRIBUTES}")
}

fn with_cookie(mut response: Response, cookie: &str) -> Response {
    // Every cookie of this module is made of valid characters.
    if let Ok(cookie) = HeaderValue::from_str(cookie)
        && response.status().is_success()
    {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    response
}

fn visiting(status: StatusCode, visit: &Visit) -> Response {
    replies::visiting(status, visit).unwrap_or_else(|| failed(StoreError::Internal))
}

fn refused(response: Response) -> Response {
    report(Category::Access);
    response
}

fn failed(error: StoreError) -> Response {
    report(error.into());
    refusal(error)
}
