//! [`Presentation`]: the typed answer of [`super::Shows`].
//!
//! Pattern: Value Object – four parts, each its own meaningful object, so a caller can never mistake the display for
//! the stored form.

use super::{DisplayText, MachineForm, Reading, SortKey};

/// What a value looks like to one reader. Name note: the answer of a [`crate::Variants`] is `crate::Shown`; this one
/// is `Presentation`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presentation {
    text: DisplayText,
    machine: MachineForm,
    sort: SortKey,
    reading: Reading,
}

impl Presentation {
    /// The parts of one answer; the accessible reading is the display text until [`Self::with_reading`] says better.
    #[must_use]
    pub fn new(text: DisplayText, machine: MachineForm, sort: SortKey) -> Self {
        let reading = Reading::new(text.as_str());
        Self {
            text,
            machine,
            sort,
            reading,
        }
    }

    /// The same answer with the reading a screen reader says.
    #[must_use]
    pub fn with_reading(mut self, reading: Reading) -> Self {
        self.reading = reading;
        self
    }

    /// What the reader sees.
    #[must_use]
    pub fn text(&self) -> &DisplayText {
        &self.text
    }

    /// The canonical form, equal for every reader.
    #[must_use]
    pub fn machine(&self) -> &MachineForm {
        &self.machine
    }

    /// The key that sorts like the value.
    #[must_use]
    pub fn sort_key(&self) -> &SortKey {
        &self.sort
    }

    /// What a screen reader says.
    #[must_use]
    pub fn reading(&self) -> &Reading {
        &self.reading
    }
}
