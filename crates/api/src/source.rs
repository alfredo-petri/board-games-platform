use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rand::distr::{Distribution, Uniform};
use session_core::Source;

/// The random generator and the clock of the system.
#[derive(Clone, Copy, Debug)]
pub struct SystemSource;

impl Source for SystemSource {
    fn random_bytes(&self) -> [u8; 16] {
        rand::random()
    }

    fn pick(&self, options: u8) -> u8 {
        // Unlike `random_range`, a `Uniform` rejects the samples that would favor some options.
        match Uniform::<u8>::new(0_u8, options) {
            Ok(indexes) => indexes.sample(&mut rand::rng()),
            Err(_) => 0,
        }
    }

    fn now_ms(&self) -> i64 {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(after) => whole_ms(after),
            Err(before) => -whole_ms(before.duration()),
        }
    }
}

fn whole_ms(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}
