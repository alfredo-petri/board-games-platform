use std::future::pending;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use api::{Deadlines, router};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderValue, Request};
use serde_json::{Value, json};
use session_core::testing::{FixtureSource, MemoryStore};
use session_core::{Creation, Reference, ReferenceDigest, Session, SessionStore, StoreError};
use tokio::time::{Instant, sleep};
use tower::ServiceExt;

pub const SESSION: &str = "/api/v1/example-session";
pub const READY: &str = "/health/ready";
pub const REFERENCE: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
pub const OTHER_REFERENCE: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE";
pub const DEADLINES: Deadlines = Deadlines {
    request: Duration::from_millis(4000),
    statement: Duration::from_millis(1000),
};

#[derive(Clone, Copy, Debug)]
pub enum Fault {
    Fails(StoreError),
    Panics(&'static str),
    Delays(Duration),
    NeverAnswers,
}

/// The adapter in memory, with faults on demand and a record of what it was asked.
#[derive(Clone, Default)]
pub struct TestStore {
    inner: Arc<Inner>,
}

#[derive(Default)]
struct Inner {
    memory: MemoryStore,
    fault: Mutex<Option<Fault>>,
    calls: Mutex<Vec<&'static str>>,
    interrupted: Mutex<Option<Instant>>,
}

impl TestStore {
    /// Applies to every call until `recover`, before the adapter does anything.
    pub fn fail_with(&self, fault: Fault) {
        *self.inner.fault.lock().expect("the fault is available") = Some(fault);
    }

    pub fn recover(&self) {
        *self.inner.fault.lock().expect("the fault is available") = None;
    }

    pub fn calls(&self) -> Vec<&'static str> {
        let calls = self.inner.calls.lock();
        calls.expect("the calls are available").clone()
    }

    /// When the last call that never answers was given up.
    pub fn interrupted(&self) -> Option<Instant> {
        let interrupted = self.inner.interrupted.lock();
        *interrupted.expect("the instant is available")
    }

    fn record(&self, call: &'static str) -> Option<Fault> {
        let calls = self.inner.calls.lock();
        calls.expect("the calls are available").push(call);
        *self.inner.fault.lock().expect("the fault is available")
    }

    /// Stores a session directly, when the test needs one that the source would not draw.
    pub async fn seed(&self, reference: &str, session: Session) {
        let reference: Reference = reference.parse().expect("a valid reference");
        let memory = &self.inner.memory;
        // Each test observes the session through the API, which reveals a failure here.
        let _ = memory.create(reference.digest(), session).await;
    }

    async fn enter(&self, call: &'static str) -> Result<(), StoreError> {
        match self.record(call) {
            None => Ok(()),
            Some(Fault::Fails(error)) => Err(error),
            Some(Fault::Panics(message)) => panic!("{message}"),
            Some(Fault::Delays(delay)) => {
                sleep(delay).await;
                Ok(())
            }
            Some(Fault::NeverAnswers) => {
                let _interruption = Interruption(Arc::clone(&self.inner));
                pending().await
            }
        }
    }
}

struct Interruption(Arc<Inner>);

impl Drop for Interruption {
    fn drop(&mut self) {
        if let Ok(mut interrupted) = self.0.interrupted.lock() {
            *interrupted = Some(Instant::now());
        }
    }
}

impl SessionStore for TestStore {
    async fn create(
        &self,
        digest: ReferenceDigest,
        session: Session,
    ) -> Result<Creation, StoreError> {
        self.enter("create").await?;
        self.inner.memory.create(digest, session).await
    }

    async fn find(&self, digest: ReferenceDigest) -> Result<Option<Session>, StoreError> {
        self.enter("find").await?;
        self.inner.memory.find(digest).await
    }

    async fn ready(&self) -> Result<(), StoreError> {
        self.enter("ready").await?;
        self.inner.memory.ready().await
    }
}

/// The routes over the store, with sessions like the ones of the contract fixtures.
pub fn app(store: &TestStore) -> Router {
    router(store.clone(), FixtureSource::default(), DEADLINES)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub status: u16,
    /// With lowercase names, in the order received.
    pub headers: Vec<(String, String)>,
    /// Null when empty, and text when it is not JSON.
    pub body: Value,
}

impl Reply {
    pub fn header(&self, name: &str) -> Vec<&str> {
        let named = self.headers.iter().filter(|(other, _)| other == name);
        named.map(|(_, value)| value.as_str()).collect()
    }

    /// Checks an error against the contract: status, code and the headers of every response.
    #[track_caller]
    pub fn assert_error(&self, status: u16, code: &str) {
        let expected = json!({ "code": code });
        assert_eq!((self.status, &self.body), (status, &expected));
        self.assert_headers();
    }

    #[track_caller]
    pub fn assert_headers(&self) {
        assert_eq!(self.header("cache-control"), ["no-store"]);
        assert_eq!(self.header("content-type"), ["application/json"]);
    }
}

pub fn request(method: &str, path: &str, references: &[&str]) -> Request<Body> {
    let mut request = Request::builder().method(method).uri(path);
    for reference in references {
        let value = HeaderValue::from_bytes(reference.as_bytes()).expect("a header value");
        request = request.header("Example-Session-Reference", value);
    }
    request.body(Body::empty()).expect("a valid request")
}

pub async fn send(app: &Router, request: Request<Body>) -> Reply {
    let response = app.clone().oneshot(request).await;
    let response = response.unwrap_or_else(|error| match error {});
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, 65_536).await.expect("a short body");
    let headers = parts.headers.iter().map(|(name, value)| {
        let value = String::from_utf8_lossy(value.as_bytes());
        (name.as_str().to_owned(), value.into_owned())
    });
    Reply {
        status: parts.status.as_u16(),
        headers: headers.collect(),
        body: match serde_json::from_slice(&bytes) {
            Ok(body) => body,
            Err(_) if bytes.is_empty() => Value::Null,
            Err(_) => Value::String(String::from_utf8_lossy(&bytes).into_owned()),
        },
    }
}

pub async fn put(app: &Router, reference: &str) -> Reply {
    send(app, request("PUT", SESSION, &[reference])).await
}

pub async fn get(app: &Router, reference: &str) -> Reply {
    send(app, request("GET", SESSION, &[reference])).await
}
