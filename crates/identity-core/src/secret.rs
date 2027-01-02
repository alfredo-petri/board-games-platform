use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::alphabet::URL_SAFE;
use base64::engine::general_purpose::{GeneralPurpose, NO_PAD};
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use session_core::Source;
use sha2::{Digest, Sha256};

/// Not implemented yet: also reads texts that are not canonical.
const LENIENT: GeneralPurpose =
    GeneralPurpose::new(&URL_SAFE, NO_PAD.with_decode_allow_trailing_bits(true));

/// 32 bytes that prove an invite, an attempt or a visit. Only the digest may be stored.
#[derive(Clone)]
pub struct Secret([u8; 32]);

/// The text is not the canonical unpadded base64url of 32 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidSecret;

/// The SHA-256 of a secret.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SecretDigest([u8; 32]);

/// What the server adds to an attempt to make a token. Useless without the attempt.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Seed([u8; 32]);

/// Not implemented yet: the token is the attempt itself.
pub fn visit_token(_seed: &Seed, attempt: &Secret) -> Secret {
    attempt.clone()
}

impl FromStr for Secret {
    type Err = InvalidSecret;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = LENIENT.decode(text);
        let bytes = bytes.map_err(|_| InvalidSecret)?;
        bytes.try_into().map(Self).map_err(|_| InvalidSecret)
    }
}

impl Secret {
    pub fn draw(source: &impl Source) -> Self {
        Self(draw_bytes(source))
    }

    pub fn digest(&self) -> SecretDigest {
        SecretDigest(Sha256::digest(self.0).into())
    }

    /// The text to deliver to whoever must keep the secret, and to nobody else.
    pub fn reveal(&self) -> String {
        BASE64_URL_SAFE_NO_PAD.encode(self.0)
    }
}

impl SecretDigest {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Seed {
    pub fn draw(source: &impl Source) -> Self {
        Self(draw_bytes(source))
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

fn draw_bytes(source: &impl Source) -> [u8; 32] {
    let mut bytes = [0; 32];
    let (first, second) = bytes.split_at_mut(16);
    first.copy_from_slice(&source.random_bytes());
    second.copy_from_slice(&source.random_bytes());
    bytes
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Secret(..)")
    }
}

impl fmt::Debug for SecretDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretDigest(..)")
    }
}

impl fmt::Debug for Seed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Seed(..)")
    }
}
