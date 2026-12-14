//! `SumRuleName`: the name of a sum rule, as a cost kind entry writes it.
//!
//! Pattern: Strategy (the name that selects it) - the set of sum rules is CLOSED at two, so the one `match` that maps a name
//! to its object stands in this file and nowhere else. Card: a registry of rules when a third one comes.

use super::{ConvertInDimension, SameUnitOnly, SumRule};
use crate::TypeProblem;

/// How the costs of one kind add up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SumRuleName {
    /// Units of the dimension convert exactly into each other (`1 h + 30 min = 1.5 h`).
    ConvertInDimension,
    /// Only equal units add (`100 EUR + 50 EUR`); another unit is refused, never converted.
    SameUnitOnly,
}

impl SumRuleName {
    /// The word in the catalog data.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::ConvertInDimension => "convert-in-dimension",
            Self::SameUnitOnly => "same-unit-only",
        }
    }

    /// Read the word of [`SumRuleName::word`].
    ///
    /// # Errors
    /// [`TypeProblem::NotInList`] for any other word.
    pub fn parse(word: &str) -> Result<Self, TypeProblem> {
        [Self::ConvertInDimension, Self::SameUnitOnly]
            .into_iter()
            .find(|name| name.word() == word)
            .ok_or(TypeProblem::NotInList)
    }
}

impl SumRuleName {
    /// The rule object of this name (the one `match` of the closed pair).
    #[must_use]
    pub fn rule(self) -> &'static dyn SumRule {
        match self {
            Self::ConvertInDimension => &ConvertInDimension,
            Self::SameUnitOnly => &SameUnitOnly,
        }
    }
}

impl std::fmt::Display for SumRuleName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}
