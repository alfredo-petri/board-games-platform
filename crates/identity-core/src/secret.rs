use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use session_core::Source;
use sha2::{Digest, Sha256};

/// Separates these tokens from any other use of the same bytes.
const TOKEN_LABEL: &[u8] = b"visit-token-v1";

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

/// The token of a visit.
///
/// A repetition of the attempt gets the same token, even if an earlier request ends after it.
/// The storage alone cannot make the token, and neither can the page.
pub fn visit_token(seed: &Seed, attempt: &Secret) -> Secret {
    let mut hasher = Sha256::new();
    hasher.update(TOKEN_LABEL);
    hasher.update(seed.0);
    hasher.update(attempt.0);
    Secret(hasher.finalize().into())
}

impl FromStr for Secret {
    type Err = InvalidSecret;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = BASE64_URL_SAFE_NO_PAD.decode(text);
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
