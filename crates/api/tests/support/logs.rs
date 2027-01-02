use std::io;
use std::sync::{Arc, LazyLock, Mutex};

use api::config::LogLevel;
use tracing::dispatcher::Dispatch;
use tracing::subscriber::DefaultGuard;

const CATEGORIES: [&str; 9] = [
    "configuration",
    "request",
    "access",
    "connection",
    "statement",
    "deadline",
    "migration",
    "unconfirmed",
    "internal",
];

/// Two subscribers that live as long as the process and write nowhere.
///
/// With fewer than two alive, tracing asks only the thread that first reaches an event whether
/// anyone wants it. A test without a capture would then silence the event for all the others.
static ALWAYS_ALIVE: LazyLock<[Dispatch; 2]> = LazyLock::new(|| {
    let silent = || Dispatch::new(api::diagnostics::subscriber(LogLevel::Info, io::sink));
    [silent(), silent()]
});

/// What the diagnostics of the API write while the guard of `capture` lives.
///
/// The capture belongs to the thread, so it needs a runtime with a single one.
#[derive(Clone, Default)]
pub struct Logs(Arc<Mutex<Vec<u8>>>);

impl Logs {
    pub fn capture(level: LogLevel) -> (Self, DefaultGuard) {
        LazyLock::force(&ALWAYS_ALIVE);
        let logs = Self::default();
        let writer = logs.clone();
        let subscriber = api::diagnostics::subscriber(level, move || writer.clone());
        (logs, tracing::subscriber::set_default(subscriber))
    }

    pub fn text(&self) -> String {
        let bytes = self.0.lock().expect("the logs are available");
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// The category of each line, which may have only the instant, the level and the target too.
    pub fn categories(&self) -> Vec<String> {
        self.text().lines().map(category).collect()
    }
}

impl io::Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("the logs are available")
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn category(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let category = match words[..] {
        [_instant, _level, _target, field] => field.strip_prefix("category="),
        _ => None,
    };
    match category {
        Some(category) if CATEGORIES.contains(&category) => category.to_owned(),
        _ => panic!("this line has more than a category: {line}"),
    }
}
