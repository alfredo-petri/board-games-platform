use std::cell::Cell;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook};

use session_core::{Cause, StoreError};
use tracing::Subscriber;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;

use crate::config::{ConfigError, LogLevel};

/// All that the diagnostics may say about a failure outside the configuration.
#[derive(Clone, Copy, Debug)]
pub enum Category {
    Request,
    /// The identity or its permissions do not allow the request.
    Access,
    Connection,
    Statement,
    Deadline,
    Migration,
    Unconfirmed,
    Internal,
}

impl Category {
    fn name(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Access => "access",
            Self::Connection => "connection",
            Self::Statement => "statement",
            Self::Deadline => "deadline",
            Self::Migration => "migration",
            Self::Unconfirmed => "unconfirmed",
            Self::Internal => "internal",
        }
    }
}

impl From<Cause> for Category {
    fn from(cause: Cause) -> Self {
        match cause {
            Cause::Connection => Self::Connection,
            Cause::Statement => Self::Statement,
            Cause::Migration => Self::Migration,
        }
    }
}

impl From<StoreError> for Category {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Unconfirmed => Self::Unconfirmed,
            StoreError::Unavailable(cause) => cause.into(),
            StoreError::Internal => Self::Internal,
        }
    }
}

pub fn report(category: Category) {
    match category {
        // The client caused it, and can repeat it at will.
        Category::Request | Category::Access => tracing::info!(category = %category.name()),
        _ => tracing::error!(category = %category.name()),
    }
}

/// Only the configuration adds the variable and its rule.
pub fn report_configuration(error: ConfigError) {
    tracing::error!(category = %"configuration", variable = %error.variable, rule = error.rule);
}

/// Sends the diagnostics of the whole process to its standard error.
///
/// By default, Rust also writes there the message of every panic, which may have forbidden data.
pub fn start(level: LogLevel) {
    // It fails only if the process has already started them.
    let _ = tracing::subscriber::set_global_default(subscriber(level, io::stderr));
    set_hook(Box::new(|_| {
        if !CAUGHT.get() {
            report(Category::Internal);
        }
    }));
}

/// Writes one line per failure, ending in its category. Nothing else may be written.
pub fn subscriber<W>(level: LogLevel, writer: W) -> impl Subscriber + Send + Sync + 'static
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let level = match level {
        LogLevel::Error => LevelFilter::ERROR,
        LogLevel::Warn => LevelFilter::WARN,
        LogLevel::Info => LevelFilter::INFO,
    };
    // The events of the libraries may have the data that this module never receives.
    let own_events = Targets::new().with_target(module_path!(), level);
    let lines = tracing_subscriber::fmt::layer().with_writer(writer);
    tracing_subscriber::registry().with(lines.with_filter(own_events))
}

thread_local! {
    /// Whether a panic of this thread returns to a caller that reports it.
    static CAUGHT: Cell<bool> = const { Cell::new(false) };
}

/// Nothing if the step panics. The caller has to report it.
pub fn catch_panic<T>(step: impl FnOnce() -> T) -> Option<T> {
    CAUGHT.set(true);
    let result = catch_unwind(AssertUnwindSafe(step));
    CAUGHT.set(false);
    result.ok()
}
