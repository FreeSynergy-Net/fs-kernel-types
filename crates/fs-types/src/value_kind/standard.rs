//! The name of the standard a value kind follows.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]).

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
        todo!("CV-1 body, after the trait review: {text}")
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
