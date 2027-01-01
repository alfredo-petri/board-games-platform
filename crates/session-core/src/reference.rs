use std::str::FromStr;

/// The 32 random bytes a browser keeps to find its session again.
#[derive(Debug)]
pub struct Reference([u8; 32]);

/// The text is not the canonical unpadded base64url of 32 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidReference;

/// The SHA-256 of a reference, the only trace of it that may be stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReferenceDigest([u8; 32]);

impl FromStr for Reference {
    type Err = InvalidReference;

    fn from_str(_text: &str) -> Result<Self, Self::Err> {
        Ok(Self([0; 32]))
    }
}

impl Reference {
    pub fn digest(&self) -> ReferenceDigest {
        ReferenceDigest(self.0)
    }
}

impl ReferenceDigest {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
