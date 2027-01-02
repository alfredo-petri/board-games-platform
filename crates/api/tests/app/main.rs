//! The API without a database.

mod configuration;
mod contract;
mod deadlines;
mod diagnostics;
mod identity;
mod identity_contract;
mod identity_failures;
mod openapi;
mod process;
mod sessions;
mod support;
mod upload;
mod visits;

#[path = "../support/client.rs"]
mod client;
#[path = "../support/logs.rs"]
mod logs;
#[path = "../support/process.rs"]
mod program;
