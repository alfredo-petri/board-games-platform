use std::fmt;
use std::str::FromStr;

/// The most characters, counted as Unicode code points.
const LONGEST: usize = 30;

/// How a visitor wants to be called. It neither is unique nor identifies anyone.
#[derive(Clone, PartialEq, Eq)]
pub struct Nickname(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidNickname;

impl FromStr for Nickname {
    type Err = InvalidNickname;

    /// Refuses instead of adjusting, so that nobody gets a name they did not write.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let length = text.chars().count();
        let fits = (1..=LONGEST).contains(&length);
        if fits && text.trim() == text && !text.chars().any(is_hidden) {
            Ok(Self(text.to_owned()))
        } else {
            Err(InvalidNickname)
        }
    }
}

/// Characters that control, hide or reorder the text around them. The contract has the same list.
fn is_hidden(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{ad}'
                | '\u{61c}'
                | '\u{115f}'..='\u{1160}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{fff9}'..='\u{fffb}'
                | '\u{e0000}'..='\u{e007f}'
        )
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
