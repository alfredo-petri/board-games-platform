use std::fmt;
use std::str::FromStr;

use sha2::{Digest, Sha256};

/// Characters of 32 bytes in base64 without padding.
const TEXT_LENGTH: usize = 43;

/// The 32 random bytes a browser keeps to find its session again.
pub struct Reference([u8; 32]);

/// The text is not the canonical unpadded base64url of 32 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidReference;

/// The SHA-256 of a reference, the only trace of it that may be stored.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReferenceDigest([u8; 32]);

impl FromStr for Reference {
    type Err = InvalidReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // This counts bytes. Whatever is not ASCII is outside the alphabet.
        if text.len() != TEXT_LENGTH {
            return Err(InvalidReference);
        }
        let mut bytes = [0; 32];
        let mut written = 0;
        // Only the lowest `pending` bits of the buffer are still to be written.
        let mut buffer = 0_u32;
        let mut pending = 0_u32;
        for symbol in text.bytes() {
            buffer = (buffer << 6) | u32::from(sextet(symbol)?);
            pending += 6;
            if pending >= 8 {
                pending -= 8;
                let [.., byte] = (buffer >> pending).to_be_bytes();
                bytes[written] = byte;
                written += 1;
            }
        }
        // The text has two bits more than 32 bytes, and the canonical one leaves them at zero.
        if buffer & 0b11 != 0 {
            return Err(InvalidReference);
        }
        Ok(Self(bytes))
    }
}

/// The value of a character of the base64url alphabet.
fn sextet(symbol: u8) -> Result<u8, InvalidReference> {
    match symbol {
        b'A'..=b'Z' => Ok(symbol - b'A'),
        b'a'..=b'z' => Ok(symbol - b'a' + 26),
        b'0'..=b'9' => Ok(symbol - b'0' + 52),
        b'-' => Ok(62),
        b'_' => Ok(63),
        _ => Err(InvalidReference),
    }
}

impl Reference {
    pub fn digest(&self) -> ReferenceDigest {
        ReferenceDigest(Sha256::digest(self.0).into())
    }
}

impl ReferenceDigest {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for Reference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Reference(..)")
    }
}

impl fmt::Debug for ReferenceDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ReferenceDigest(..)")
    }
}
