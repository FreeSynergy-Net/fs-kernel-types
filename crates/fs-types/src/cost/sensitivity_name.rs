//! The name of a sensitivity class of a cost kind.
//!
//! Pattern: Value Object - checked once. The classes (`normal`, `pay`) are DATA; what a class means (share per board, sums
//! from at least three contributors) is enforced in the door (LN-6), never by a branch on the name here.

use super::words;
use crate::{CheckedName, TypeProblem};

/// Pattern: Value Object - the name of a sensitivity class: one lower-case word of ASCII letters, digits and `-` (the first a
/// letter, no `-` at the edge, no `--`), at most 64 bytes, no dot. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SensitivityName {
    name: String,
}

impl CheckedName for SensitivityName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        words::check(text, false)?;
        Ok(Self {
            name: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for SensitivityName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
