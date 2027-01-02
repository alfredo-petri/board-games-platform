use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use api::config::{Config, IdentityConfig, LogLevel};
use serde_json::json;
use session_postgres::PgConnectOptions;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::client::{self, Reply};

pub const SESSION: &str = "/api/v1/example-session";
pub const LIVE: &str = "/health/live";
pub const READY: &str = "/health/ready";

/// The limits of the configuration, in milliseconds.
#[derive(Clone, Copy)]
pub struct Limits {
    pub connections: u32,
    pub acquire: u64,
    pub statement: u64,
    pub request: u64,
}

pub const DEFAULTS: Limits = Limits {
    connections: 4,
    acquire: 500,
    statement: 1000,
    request: 4000,
};

/// Enough to observe the barrier and lower it.
pub const PATIENT: Limits = Limits {
    connections: 4,
    acquire: 500,
    statement: 3000,
    request: 5000,
};

/// An instance of the API on a port of its own, stopped when dropped.
pub struct Api {
    pub address: SocketAddr,
    server: JoinHandle<()>,
}

impl Api {
    pub async fn start(database: PgConnectOptions, limits: Limits) -> Self {
        Self::start_with(database, limits, None).await
    }

    /// With the identity mode on and visits of one hour.
    pub async fn start_with_visits(database: PgConnectOptions, limits: Limits) -> Self {
        let visit_lifetime = Duration::from_secs(3600);
        Self::start_with(database, limits, Some(IdentityConfig { visit_lifetime })).await
    }

    async fn start_with(
        database: PgConnectOptions,
        limits: Limits,
        identity: Option<IdentityConfig>,
    ) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await;
        let listener = listener.expect("find a port");
        let address = listener.local_addr().expect("read the address");
        let app = api::app(&Config {
            database,
            address,
            log_level: LogLevel::Info,
            max_connections: limits.connections,
            acquire_timeout: Duration::from_millis(limits.acquire),
            statement_timeout: Duration::from_millis(limits.statement),
            request_timeout: Duration::from_millis(limits.request),
            identity,
        });
        let server = tokio::spawn(async move {
            api::serve(listener, app).await.expect("serve the API");
        });
        Self { address, server }
    }

    pub async fn request(&self, method: &str, path: &str, reference: Option<&str>) -> Reply {
        let reply = client::request(self.address, method, path, reference).await;
        reply.expect("the API answers")
    }

    pub async fn put(&self, reference: &str) -> Reply {
        self.request("PUT", SESSION, Some(reference)).await
    }

    pub async fn get(&self, reference: &str) -> Reply {
        self.request("GET", SESSION, Some(reference)).await
    }

    /// The status of a health check.
    pub async fn status(&self, path: &str) -> u16 {
        self.request("GET", path, None).await.status
    }

    /// A PUT that runs while the test does something else.
    pub fn spawn_put(&self, reference: &'static str) -> JoinHandle<Reply> {
        let address = self.address;
        tokio::spawn(async move {
            let reply = client::request(address, "PUT", SESSION, Some(reference)).await;
            reply.expect("the API answers")
        })
    }
}

impl Drop for Api {
    fn drop(&mut self) {
        self.server.abort();
    }
}

#[track_caller]
pub fn assert_code(reply: &Reply, status: u16, code: &str) {
    let expected = json!({ "code": code });
    assert_eq!((reply.status, &reply.body), (status, &expected));
}
