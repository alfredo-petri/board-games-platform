//! The API with a PostgreSQL server in `DATABASE_URL`, where each test creates its own database.

mod availability;
mod identity;
mod migrations;
mod proxy;
mod server;
mod sessions;

#[path = "../support/client.rs"]
mod client;
#[path = "../support/logs.rs"]
mod logs;
#[path = "../support/process.rs"]
mod program;

/// Encodes the bytes from 0 to 31.
const REFERENCE: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";
const DIGEST: &str = "630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd";
const OTHER_REFERENCE: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAE";
