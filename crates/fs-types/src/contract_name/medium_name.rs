//! The name of a medium: the form a variant takes (`picture-2d`, `sound`).
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - checked once, then read as written. The names are
//! DATA (entries of the media catalog), never a list in code; a new medium is a new entry that passes this check.

use super::CheckedName;
use crate::TypeProblem;

/// The longest name of a medium, in bytes.
pub const MEDIUM_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a medium: 1 to [`MEDIUM_NAME_MAX`] bytes of lower-case ASCII letters, digits and
/// `-`, the first a letter, no `-` at the end and no `--`. Case counts. No `Default`: there is no empty medium.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediumName {
    name: String,
}

impl CheckedName for MediumName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > MEDIUM_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if !first.is_ascii_lowercase()
            || !text.bytes().all(inside)
            || text.ends_with('-')
            || text.contains("--")
        {
            return Err(TypeProblem::Character);
        }
        Ok(Self {
            name: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for MediumName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
