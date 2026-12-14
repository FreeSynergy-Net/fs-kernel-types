//! `ScaleName`: the name of one of the three scales, as a dimension entry writes it.
//!
//! Pattern: Strategy (the name that selects it) - the set of scales is CLOSED at three, so the one `match` that maps a name to
//! its object stands here and nowhere else; a dimension names its scale as data.

use super::{AffineScale, LinearScale, LogarithmicScale, Scale};
use crate::TypeProblem;

/// Which scale a dimension counts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ScaleName {
    /// Zero is a true zero, values add (mass, length, duration of a process).
    Linear,
    /// A zero with an offset: a point on it cannot be added to a point (temperature in Celsius).
    Affine,
    /// Values are on a logarithmic scale (UCUM special units such as dB): they order, they do not add.
    Logarithmic,
}

impl ScaleName {
    /// The word in the catalog data.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Affine => "affine",
            Self::Logarithmic => "logarithmic",
        }
    }

    /// Read the word of [`ScaleName::word`].
    ///
    /// # Errors
    /// [`TypeProblem::NotInList`] for any other word.
    pub fn parse(word: &str) -> Result<Self, TypeProblem> {
        [Self::Linear, Self::Affine, Self::Logarithmic]
            .into_iter()
            .find(|name| name.word() == word)
            .ok_or(TypeProblem::NotInList)
    }

    /// The scale object of this name.
    #[must_use]
    pub fn scale(self) -> &'static dyn Scale {
        match self {
            Self::Linear => &LinearScale,
            Self::Affine => &AffineScale,
            Self::Logarithmic => &LogarithmicScale,
        }
    }
}

impl std::fmt::Display for ScaleName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}
