//! `DependencyRelation`: the four temporal relations between two tasks of RFC 9253 section 4.
//!
//! Pattern: Value Object (a closed set FIXED BY A STANDARD: RFC 9253 names exactly four). It holds no text and no icon (those are
//! data looked up by name); the one table of (variant, word) is the only place the words stand, and the word is read once at the
//! edge (wire, file, import) into the object, so nothing inside compares strings.

use std::str::FromStr;

use crate::TypeProblem;

/// How two tasks depend on each other in time (RFC 9253 section 4). `#[non_exhaustive]`: only the RFC could add one.
///
/// The names are our words for the RFC 9253 values: the RFC spells them `FINISHTOSTART` and so on (iCalendar `RELTYPE`); the
/// iCalendar format package maps the RFC spelling at its own edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum DependencyRelation {
    /// The successor cannot start until the predecessor finishes.
    FinishToStart,
    /// The successor cannot start until the predecessor starts.
    StartToStart,
    /// The successor cannot finish until the predecessor finishes.
    FinishToFinish,
    /// The successor cannot finish until the predecessor starts.
    StartToFinish,
}

/// The (variant, word) table of [`DependencyRelation`], in the order of the enum: the one place the wire names stand.
pub const DEPENDENCY_RELATIONS: &[(DependencyRelation, &str)] = &[
    (DependencyRelation::FinishToStart, "finish-to-start"),
    (DependencyRelation::StartToStart, "start-to-start"),
    (DependencyRelation::FinishToFinish, "finish-to-finish"),
    (DependencyRelation::StartToFinish, "start-to-finish"),
];

impl DependencyRelation {
    /// The word of this relation, one of the words of [`DEPENDENCY_RELATIONS`].
    #[must_use]
    pub fn word(self) -> &'static str {
        DEPENDENCY_RELATIONS
            .iter()
            .find(|(relation, _)| *relation == self)
            .map_or("", |(_, word)| word)
    }

    /// The relation of a word, the reverse of [`Self::word`]; `None` for every other word (no case folding, no trimming, never a guess).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        DEPENDENCY_RELATIONS
            .iter()
            .find(|(_, known)| *known == word)
            .map(|(relation, _)| *relation)
    }
}

/// Reads the word at the edge: [`TypeProblem::NotInList`] for every text that is not exactly one of the four words.
impl FromStr for DependencyRelation {
    type Err = TypeProblem;

    fn from_str(text: &str) -> Result<Self, TypeProblem> {
        Self::from_word(text).ok_or(TypeProblem::NotInList)
    }
}

#[cfg(test)]
mod tests {
    use super::{DEPENDENCY_RELATIONS, DependencyRelation};

    /// A match over every variant WITHOUT a wildcard (allowed inside the defining crate): a new variant that has no row in the
    /// table fails to compile here, and the table must hold exactly the variants named.
    #[test]
    fn every_variant_has_a_word_row() {
        for (relation, _) in DEPENDENCY_RELATIONS {
            let position = match relation {
                DependencyRelation::FinishToStart => 0,
                DependencyRelation::StartToStart => 1,
                DependencyRelation::FinishToFinish => 2,
                DependencyRelation::StartToFinish => 3,
            };
            assert_eq!(DEPENDENCY_RELATIONS[position].0, *relation);
            assert_ne!(relation.word(), "");
        }
    }
}
