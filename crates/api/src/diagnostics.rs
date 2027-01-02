use std::io;

use session_core::Cause;
use tracing::Subscriber;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;

use crate::config::{ConfigError, LogLevel};

/// All that the diagnostics may say about a failure outside the configuration.
#[derive(Clone, Copy, Debug)]
pub enum Category {
    Connection,
    Statement,
    Migration,
    Internal,
}

impl Category {
    fn name(self) -> &'static str {
        match self {
            Self::Connection => "connection",
            Self::Statement => "statement",
            Self::Migration => "migration",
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

pub fn report(category: Category) {
    tracing::error!(category = %category.name());
}

/// Only the configuration adds the variable and its rule.
pub fn report_configuration(error: ConfigError) {
    tracing::error!(category = %"configuration", variable = %error.variable, rule = error.rule);
}

/// Sends the diagnostics of the whole process to its standard error.
pub fn start(level: LogLevel) {
    // It fails only if the process has already started them.
    let _ = tracing::subscriber::set_global_default(subscriber(level, io::stderr));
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
