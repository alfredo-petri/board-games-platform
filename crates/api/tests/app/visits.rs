//! The routes of visits over a storage in memory, with faults on demand.

use std::future::pending;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use api::identity_router;
use axum::Router;
use axum::body::Body;
use axum::http::Request;
use identity_core::testing::{MemoryVisits, Rows, StoredInvite, StoredVisit};
use identity_core::{Entered, Entry, Nickname, SecretDigest, Visit, VisitStore};
use session_core::StoreError;
use session_core::testing::FixtureSource;
use tokio::time::sleep;

use crate::support::{DEADLINES, Fault, Reply, send};

pub const VISIT: &str = "/api/v1/visit";
pub const PROJECTS: &str = "/api/v1/trial-projects";
pub const SAME_ORIGIN: (&str, &str) = ("Sec-Fetch-Site", "same-origin");
pub const JSON: (&str, &str) = ("Content-Type", "application/json");

/// Every route that needs an active visit, with a valid body.
pub const WITH_SESSION: [(&str, &str, &str); 4] = [
    ("GET", VISIT, ""),
    ("PATCH", VISIT, r#"{"nickname":"Bia Lua"}"#),
    ("DELETE", VISIT, ""),
    ("POST", PROJECTS, ""),
];

/// The adapter in memory, with faults on demand and a record of what it was asked.
#[derive(Clone, Default)]
pub struct TestVisits {
    inner: Arc<Inner>,
}

#[derive(Default)]
struct Inner {
    memory: MemoryVisits,
    fault: Mutex<Option<Fault>>,
    calls: Mutex<Vec<&'static str>>,
}

impl TestVisits {
    /// Applies to every call, before the adapter does anything.
    pub fn fail_with(&self, fault: Fault) {
        *self.inner.fault.lock().expect("the fault is available") = Some(fault);
    }

    pub fn calls(&self) -> Vec<&'static str> {
        let calls = self.inner.calls.lock();
        calls.expect("the calls are available").clone()
    }

    pub fn rows(&self) -> &impl Rows {
        &self.inner.memory
    }

    async fn record(&self, call: &'static str) -> Result<(), StoreError> {
        let calls = self.inner.calls.lock();
        calls.expect("the calls are available").push(call);
        let fault = *self.inner.fault.lock().expect("the fault is available");
        match fault {
            None => Ok(()),
            Some(Fault::Fails(error)) => Err(error),
            Some(Fault::Panics(message)) => panic!("{message}"),
            Some(Fault::Delays(delay)) => {
                sleep(delay).await;
                Ok(())
            }
            Some(Fault::NeverAnswers) => pending().await,
        }
    }
}

impl VisitStore for TestVisits {
    async fn enter(&self, entry: Entry) -> Result<Entered, StoreError> {
        self.record("enter").await?;
        self.inner.memory.enter(entry).await
    }

    async fn read(&self, token: SecretDigest, now_ms: i64) -> Result<Option<Visit>, StoreError> {
        self.record("read").await?;
        self.inner.memory.read(token, now_ms).await
    }

    async fn rename(
        &self,
        token: SecretDigest,
        nickname: Nickname,
        now_ms: i64,
    ) -> Result<Option<Visit>, StoreError> {
        self.record("rename").await?;
        self.inner.memory.rename(token, nickname, now_ms).await
    }

    async fn erase(&self, token: SecretDigest, now_ms: i64) -> Result<bool, StoreError> {
        self.record("erase").await?;
        self.inner.memory.erase(token, now_ms).await
    }
}

/// The routes, with a clock fixed at the instant of the fixtures and visits of one hour.
pub fn app(visits: &TestVisits) -> Router {
    let lifetime = Duration::from_secs(3600);
    let source = FixtureSource::default();
    identity_router(visits.clone(), source, DEADLINES.request, lifetime)
}

/// An unused invite with the secret of the letter B.
pub async fn with_invite() -> (TestVisits, StoredInvite) {
    let visits = TestVisits::default();
    let invite = StoredInvite::new(1, 'B');
    visits.rows().put_invite(&invite).await;
    (visits, invite)
}

/// The active visit of "Bia", from the invite B and the attempt C.
pub async fn with_visit() -> (TestVisits, StoredVisit) {
    let visits = TestVisits::default();
    let invite = StoredInvite::new(1, 'B');
    let visit = StoredVisit::new(&invite, 'C', "Bia");
    visits.rows().put_both(&invite, &visit).await;
    (visits, visit)
}

pub fn cookie(visit: &StoredVisit) -> String {
    format!("__Host-visit={}", visit.token().reveal())
}

/// The body of an entry as "Bia" with the secrets of the letters.
pub fn entry(invite: char, attempt: char) -> String {
    let zeros = "A".repeat(42);
    format!(r#"{{"invite":"{invite}{zeros}","attempt":"{attempt}{zeros}","nickname":"Bia"}}"#)
}

pub async fn call(
    app: &Router,
    (method, path): (&str, &str),
    headers: &[(&str, &str)],
    body: &str,
) -> Reply {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let request = request.body(Body::from(body.to_owned()));
    send(app, request.expect("a valid request")).await
}

/// An entry as the page sends it.
pub async fn enter(app: &Router, body: &str) -> Reply {
    call(app, ("POST", VISIT), &[SAME_ORIGIN, JSON], body).await
}
