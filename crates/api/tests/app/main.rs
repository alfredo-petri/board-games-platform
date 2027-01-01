//! The API without a database.

mod configuration;
mod contract;
mod deadlines;
mod diagnostics;
mod openapi;
mod process;
mod sessions;
mod support;

#[path = "../support/client.rs"]
mod client;
#[path = "../support/logs.rs"]
mod logs;
#[path = "../support/process.rs"]
mod program;
