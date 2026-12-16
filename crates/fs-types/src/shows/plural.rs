//! [`PluralCategory`]: the CLDR plural classes.
//!
//! Pattern: Value Object – a fact fixed by a standard (CLDR plural rules); the closed set is the standard's.

/// The plural class of a count in a language (CLDR). Which class a count falls in is the language's; the adapter
/// knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PluralCategory {
    /// `zero`.
    Zero,
    /// `one`.
    One,
    /// `two`.
    Two,
    /// `few`.
    Few,
    /// `many`.
    Many,
    /// `other`, the class every language has.
    Other,
}
