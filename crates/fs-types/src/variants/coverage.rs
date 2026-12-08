//! What a release requires, what is missing of it, and why something differs from the shared thing.
//!
//! Pattern: Value Object – three small facts, each checked where it is made.

use crate::{BasicValue, Language, Text, TypeProblem};

/// Pattern: Value Object – the values a release requires on one axis. The list is data (a profile), not code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Required<A = Language>(Vec<A>);

impl<A> Required<A> {
    /// These values.
    #[must_use]
    pub fn new(values: Vec<A>) -> Self {
        Self(values)
    }

    /// The required values.
    #[must_use]
    pub fn all(&self) -> &[A] {
        &self.0
    }
}

/// Pattern: Value Object – which required values are missing (none = complete).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coverage<A = Language>(Vec<A>);

impl<A> Coverage<A> {
    /// The coverage with these values missing.
    #[must_use]
    pub fn lacking(missing: Vec<A>) -> Self {
        Self(missing)
    }

    /// The missing values.
    #[must_use]
    pub fn missing(&self) -> &[A] {
        &self.0
    }

    /// True when nothing required is missing.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.0.is_empty()
    }
}

/// Pattern: Value Object – why a local thing overrides a shared one: one line, never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(Text);

impl Reason {
    /// The reason as written.
    ///
    /// # Errors
    /// `Empty`, `Character`, `TooLong`: it is not one line of text.
    pub fn parse(written: &str) -> Result<Self, TypeProblem> {
        Text::parse(written).map(Self)
    }

    /// The line.
    #[must_use]
    pub fn text(&self) -> &Text {
        &self.0
    }
}
