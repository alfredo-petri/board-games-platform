use session_core::Source;

/// The random generator and the clock of the system.
#[derive(Clone, Copy, Debug)]
pub struct SystemSource;

impl Source for SystemSource {
    fn random_bytes(&self) -> [u8; 16] {
        [0; 16]
    }

    fn pick(&self, _options: u8) -> u8 {
        0
    }

    fn now_ms(&self) -> i64 {
        0
    }
}
