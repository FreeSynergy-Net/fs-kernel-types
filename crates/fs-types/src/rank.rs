//! `Rank`: the place of one thing in a hand-ordered list, and `Placement`, the wish for a new place.
//!
//! Pattern: Value Object – a checked text compared by its BYTES. The order is a property of the VALUE, not of the scheme that made
//! it (CUT-rank R1): every [`crate::RankScheme`] makes ranks in this one order space, so ranks of two schemes sort next to each
//! other. The text is read once at the edge ([`Rank::parse`], parse don't validate); nothing inside holds a bare string.

use std::fmt;

use crate::TypeProblem;

/// The longest text of a [`Rank`] in bytes. A floor of the format, not a taste: a column that stores ranks must hold this much
/// (the one implementor so far writes lower-case hexadecimal and stays far below it).
pub const RANK_TEXT_MAX: usize = 256;

/// The place of one thing in a hand-ordered list.
///
/// Valid text (conservative, and a superset of every scheme's alphabet so far): not empty, at most [`RANK_TEXT_MAX`] bytes, only
/// printable ASCII without space (`!` to `~`). Order and equality are those of the bytes of the text, so a database column of
/// the text sorts like the ranks in memory. Whether a text is a rank *of a scheme* is that scheme's business (it answers
/// [`crate::NoRoom`] for a rank it cannot place next to).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(String);

impl Rank {
    /// The ONE way in from text (wire, file, database column): [`TypeProblem::Empty`], [`TypeProblem::TooLong`] or
    /// [`TypeProblem::Character`] (anything but `!`..=`~`, so no space, control character or non-ASCII). No trimming, no repair.
    ///
    /// # Errors
    /// The refusal named above.
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > RANK_TEXT_MAX {
            return Err(TypeProblem::TooLong);
        }
        if !text.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    /// The text form, for a storage column; [`Rank::parse`] reads it back to an equal rank.
    #[must_use]
    pub fn as_text(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Where a new rank is wanted. `#[non_exhaustive]`: a wish may be added.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Placement {
    /// The start rank of an EMPTY list. In a list that has ranks already ask [`Placement::Before`] with the lowest one: a scheme
    /// has no list and no memory, so `First` cannot know what is in it.
    First,
    /// Directly after this rank (and before everything that is after it).
    After(Rank),
    /// Directly before this rank (and after everything that is before it).
    Before(Rank),
    /// Strictly between two ranks; the first must sort below the second.
    Between(Rank, Rank),
}

#[cfg(test)]
mod tests {
    use super::{RANK_TEXT_MAX, Rank};
    use crate::TypeProblem;

    #[test]
    fn parse_refuses_what_is_no_rank() {
        assert_eq!(Rank::parse(""), Err(TypeProblem::Empty));
        assert_eq!(Rank::parse(" a"), Err(TypeProblem::Character));
        assert_eq!(Rank::parse("a\tb"), Err(TypeProblem::Character));
        assert_eq!(Rank::parse("ä"), Err(TypeProblem::Character));
        assert_eq!(
            Rank::parse(&"a".repeat(RANK_TEXT_MAX + 1)),
            Err(TypeProblem::TooLong)
        );
    }

    #[test]
    fn parse_keeps_the_text_and_orders_by_bytes() {
        let low = Rank::parse("7f").unwrap();
        let high = Rank::parse("80").unwrap();
        assert_eq!(low.as_text(), "7f");
        assert_eq!(low.to_string(), "7f");
        assert!(low < high);
        assert!(Rank::parse("A").unwrap() < Rank::parse("a").unwrap());
        assert!(Rank::parse(&"a".repeat(RANK_TEXT_MAX)).is_ok());
    }
}
