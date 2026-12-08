//! The name of a mark kind of a text.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - the one word a field's data and the text model
//! use for the same mark kind (`mention`, `link`, `footnote-ref`).

use super::CheckedName;
use crate::TypeProblem;

/// The longest name of a mark kind, in bytes.
pub const MARK_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a mark kind: `[a-z][a-z0-9-]*`, at most [`MARK_NAME_MAX`] bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MarkName(String);

impl CheckedName for MarkName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > MARK_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if !first.is_ascii_lowercase() || !text.bytes().all(plain) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for MarkName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
