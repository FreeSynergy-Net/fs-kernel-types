//! The name of a dimension of quantities.
//!
//! Pattern: Value Object - checked once, then read as written. It names one dimension (`mass`, `length`, `thermal-difference`);
//! the names are DATA of the dimension catalog (the UCUM `property` of the unit table), never a list in code.

use super::CheckedName;
use crate::TypeProblem;

/// The longest name of a dimension, in bytes.
pub const DIMENSION_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a dimension: 1 to [`DIMENSION_NAME_MAX`] bytes of lower-case ASCII letters, digits and
/// `-`, the first a letter, no `-` at the end and no `--`. Case counts. No `Default`: there is no empty dimension.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DimensionName {
    name: String,
}

impl CheckedName for DimensionName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > DIMENSION_NAME_MAX {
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

impl std::fmt::Display for DimensionName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
