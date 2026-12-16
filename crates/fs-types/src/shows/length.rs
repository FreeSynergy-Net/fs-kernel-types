//! [`ShowLength`]: how much of a value is shown.
//!
//! Pattern: Value Object – a closed pair; read where a [`super::Formats`] kind picks its pattern.

/// How much of a value is shown. A closed pair (`12.03.26` / `12. March 2026`); a third form would be a new decision
/// for every kind, so it is not a free word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShowLength {
    /// The form for a table cell or a narrow place.
    #[default]
    Short,
    /// The form for a detail view or a sentence.
    Long,
}
