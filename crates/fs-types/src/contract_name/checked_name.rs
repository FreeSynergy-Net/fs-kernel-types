//! [`CheckedName`]: what every checked name is.
//!
//! Pattern: Layer Supertype - one base for every checked name of a contract.

use crate::TypeProblem;

/// Pattern: Layer Supertype - what every checked name of a contract is: parsed once, then read as written.
pub trait CheckedName: Sized + Clone + Eq + std::hash::Hash + Ord + std::fmt::Display {
    /// The name `text`, kept exactly as written (no trimming, no change of case).
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character`: `text` does not have the form of this name.
    fn parse(text: &str) -> Result<Self, TypeProblem>;

    /// The name as text, for the outer edge only (wire, file, database column, message).
    fn as_str(&self) -> &str;
}
