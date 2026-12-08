//! The name of the standard a value kind follows.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]).

use crate::value::bad_char;
use crate::{CheckedName, TypeProblem};

/// The longest name of a standard, in bytes.
pub const STANDARD_NAME_MAX: usize = 256;

/// Pattern: Value Object - the standard a kind IS a kind of, as written (`RFC 9553 Card`, or its URI): one line, not
/// empty, at most [`STANDARD_NAME_MAX`] bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StandardName {
    name: String,
}

impl CheckedName for StandardName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.trim().is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > STANDARD_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        if text.chars().any(bad_char) {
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

impl std::fmt::Display for StandardName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
