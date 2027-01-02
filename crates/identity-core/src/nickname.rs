use std::fmt;
use std::str::FromStr;

/// How a visitor wants to be called. It neither is unique nor identifies anyone.
#[derive(Clone, PartialEq, Eq)]
pub struct Nickname(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidNickname;

impl FromStr for Nickname {
    type Err = InvalidNickname;

    /// Not implemented yet: accepts everything.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self(text.to_owned()))
    }
}

impl Nickname {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Nickname {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Nickname(..)")
    }
}
