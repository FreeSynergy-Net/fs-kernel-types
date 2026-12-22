//! `DayPart`: whether it is day, civil twilight or night at a place and an instant.
//!
//! Pattern: Value Object (a closed set FIXED BY ASTRONOMY: the sun above the horizon, up to six degrees below it, further below). It holds
//! no text and no icon (those are data looked up by name); it is computed elsewhere (fs-lib-geo, asked through the command of the
//! place module) and only TOLD to whoever shows it (a clock face, a weather icon), so no component computes the sun.

/// The part of the day at a place and an instant. `#[non_exhaustive]`: nautical and astronomical twilight can be added later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum DayPart {
    /// The sun is above the horizon.
    Day,
    /// The sun is below the horizon but not further than six degrees (civil twilight).
    CivilTwilight,
    /// The sun is more than six degrees below the horizon.
    Night,
}

/// The words of [`DayPart`] in the order of the enum (the wire and the data files).
pub const DAY_PART_WORDS: &[&str] = &["day", "civil-twilight", "night"];

impl DayPart {
    /// The word of this part, one of [`DAY_PART_WORDS`].
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Day => DAY_PART_WORDS[0],
            Self::CivilTwilight => DAY_PART_WORDS[1],
            Self::Night => DAY_PART_WORDS[2],
        }
    }

    /// The part of a word, the reverse of [`Self::word`]; `None` for every other word (never a guess).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Day, Self::CivilTwilight, Self::Night]
            .into_iter()
            .find(|part| part.word() == word)
    }
}
