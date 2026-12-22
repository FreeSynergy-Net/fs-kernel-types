//! The fixed source id of a set of sample works.
//!
//! Pattern: Value Object - checked once, then read as written. It is the name a program points to (`picture.sample`, `sound.sample`)
//! for the sample data a module ships; the one truth is the data file.

use super::CheckedName;
use crate::TypeProblem;

/// The longest source id, in bytes.
pub const SAMPLE_SOURCE_MAX: usize = 128;

/// Pattern: Value Object - the source id of a set of samples (`drawing.sample`): two or more dotted parts, each of lower-case ASCII
/// letters, digits and `-`, each starting with a letter; 1 to [`SAMPLE_SOURCE_MAX`] bytes. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SampleSource {
    name: String,
}

impl CheckedName for SampleSource {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > SAMPLE_SOURCE_MAX {
            return Err(TypeProblem::TooLong);
        }
        let part = |p: &str| {
            p.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        if text.split('.').count() < 2 || !text.split('.').all(part) {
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

impl std::fmt::Display for SampleSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
