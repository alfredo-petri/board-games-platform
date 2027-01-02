use std::future::poll_fn;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, HttpBody};
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{MethodRouter, get};
use session_core::{
    Creation, Reference, Session, SessionStore, Source, StoreError, create_session, find_session,
};
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};

use crate::diagnostics::{Category, catch_panic, report};
use crate::replies;

#[derive(Clone, Copy, Debug)]
pub struct Deadlines {
    /// The absolute limit of each response.
    pub request: Duration,
    /// Added to `request`, the absolute limit of the task that writes.
    pub statement: Duration,
}

struct Api<S, G> {
    store: S,
    source: G,
    deadlines: Deadlines,
    /// Dropped with the last connection and the last write.
    _in_use: oneshot::Sender<()>,
}

pub fn router<S, G>(store: S, source: G, deadlines: Deadlines) -> Router
where
    S: SessionStore,
    G: Source,
{
    router_in_use(store, source, deadlines).0
}

/// Also returns what ends when no connection or write uses the routes any more.
pub fn router_in_use<S, G>(
    store: S,
    source: G,
    deadlines: Deadlines,
) -> (Router, oneshot::Receiver<()>)
where
    S: SessionStore,
    G: Source,
{
    let (in_use, finished) = oneshot::channel();
    let api = Arc::new(Api {
        store,
        source,
        deadlines,
        _in_use: in_use,
    });
    let session = get(find::<S, G>).put(create::<S, G>);
    let router = Router::new()
        .route("/api/v1/example-session", only(session, "GET, PUT"))
        .route("/health/live", only(get(live), "GET"))
        .route("/health/ready", only(get(ready::<S, G>), "GET"))
        .fallback(|| async { replies::route_not_found() })
        .with_state(api);
    (router, finished)
}

/// Refuses the other methods, including the HEAD that axum would answer as a GET.
pub fn only<T>(methods: MethodRouter<T>, allowed: &'static str) -> MethodRouter<T>
where
    T: Clone + Send + Sync + 'static,
{
    let refuse = move || async move { replies::method_not_allowed(allowed) };
    methods.head(refuse).fallback(refuse)
}

async fn live() -> Response {
    replies::healthy()
}

async fn ready<S, G>(State(api): State<Arc<Api<S, G>>>) -> Response
where
    S: SessionStore,
    G: Source,
{
    let deadline = Instant::now() + api.deadlines.request;
    match timeout_at(deadline, guard(api.store.ready())).await {
        Ok(Ok(())) => replies::healthy(),
        Ok(Err(error)) => {
            report(error.into());
            replies::unavailable()
        }
        Err(_) => expired(),
    }
}

async fn find<S, G>(State(api): State<Arc<Api<S, G>>>, headers: HeaderMap) -> Response
where
    S: SessionStore,
    G: Source,
{
    let deadline = Instant::now() + api.deadlines.request;
    let Some(reference) = only_reference(&headers) else {
        return invalid_request();
    };
    let finding = guard(find_session(&api.store, &reference));
    match timeout_at(deadline, finding).await {
        Ok(Ok(Some(session))) => recorded(StatusCode::OK, session),
        Ok(Ok(None)) => replies::session_not_found(),
        Ok(Err(error)) => {
            report(error.into());
            refusal(error)
        }
        Err(_) => expired(),
    }
}

async fn create<S, G>(State(api): State<Arc<Api<S, G>>>, request: Request) -> Response
where
    S: SessionStore,
    G: Source,
{
    let deadline = Instant::now() + api.deadlines.request;
    let Some(reference) = only_reference(request.headers()) else {
        return invalid_request();
    };
    match timeout_at(deadline, ends_empty(request.into_body())).await {
        Ok(true) => {}
        Ok(false) => return invalid_request(),
        Err(_) => return expired(),
    }
    // From here on, neither the deadline nor a client that leaves stops the write.
    let writing = tokio::spawn(write(api, reference, deadline));
    match timeout_at(deadline, writing).await {
        Ok(Ok(Ok(Creation::Created(session)))) => recorded(StatusCode::CREATED, session),
        Ok(Ok(Ok(Creation::Existing(session)))) => recorded(StatusCode::OK, session),
        Ok(Ok(Err(error))) => refusal(error),
        // The task goes on and reports its own end, unless the whole process is stopping.
        Ok(Err(_)) | Err(_) => replies::unavailable(),
    }
}

/// Writes until the ceiling, and reports at most one failure of the request.
async fn write<S, G>(
    api: Arc<Api<S, G>>,
    reference: Reference,
    deadline: Instant,
) -> Result<Creation, StoreError>
where
    S: SessionStore,
    G: Source,
{
    let ceiling = deadline + api.deadlines.statement;
    let creating = guard(create_session(&api.store, &api.source, &reference));
    let creation = timeout_at(ceiling, creating).await;
    let creation = creation.unwrap_or(Err(StoreError::Unconfirmed));
    match &creation {
        Err(error) => report((*error).into()),
        // The session is stored, but the response has already given up on it.
        Ok(_) if Instant::now() > deadline => report(Category::Deadline),
        Ok(_) => {}
    }
    creation
}

/// The reference, if its header appears once and is valid.
fn only_reference(headers: &HeaderMap) -> Option<Reference> {
    let mut values = headers.get_all("Example-Session-Reference").iter();
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    value.to_str().ok()?.parse().ok()
}

/// Waits for the end of the body, or for its first byte, which is enough to refuse it.
async fn ends_empty(mut body: Body) -> bool {
    loop {
        match poll_fn(|cx| Pin::new(&mut body).poll_frame(cx)).await {
            None => return true,
            Some(Ok(frame)) if frame.data_ref().is_none_or(|data| data.is_empty()) => {}
            // A byte, or a body cut before its end.
            Some(_) => return false,
        }
    }
}

/// Turns a panic of the work into an internal error.
pub async fn guard<T>(work: impl Future<Output = Result<T, StoreError>>) -> Result<T, StoreError> {
    let mut work = pin!(work);
    poll_fn(|cx| {
        let step = catch_panic(|| work.as_mut().poll(cx));
        step.unwrap_or(Poll::Ready(Err(StoreError::Internal)))
    })
    .await
}

fn recorded(status: StatusCode, session: Session) -> Response {
    replies::recorded(status, session).unwrap_or_else(|| {
        report(Category::Internal);
        replies::internal_error()
    })
}

pub fn invalid_request() -> Response {
    report(Category::Request);
    replies::invalid_request()
}

pub fn expired() -> Response {
    report(Category::Deadline);
    replies::unavailable()
}

pub fn refusal(error: StoreError) -> Response {
    match error {
        StoreError::Internal => replies::internal_error(),
        StoreError::Unconfirmed | StoreError::Unavailable(_) => replies::unavailable(),
    }
}
