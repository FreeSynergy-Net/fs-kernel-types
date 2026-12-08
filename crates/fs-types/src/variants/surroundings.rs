//! What a viewer is surrounded by.
//!
//! Pattern: Context Object – built once, handed to every answer, replaced (never changed) when a setting changes.

use super::{CommonSets, LanguageChain};

/// Pattern: Context Object – one chain per axis plus the shared sets. A new axis (theme, scale) is a new field.
#[derive(Clone, Debug)]
pub struct Surroundings {
    languages: LanguageChain,
    common: CommonSets,
}

impl Surroundings {
    /// These languages and these shared sets.
    #[must_use]
    pub fn new(languages: LanguageChain, common: CommonSets) -> Self {
        Self { languages, common }
    }

    /// The reader's languages.
    #[must_use]
    pub fn languages(&self) -> &LanguageChain {
        &self.languages
    }

    /// The shared sets.
    #[must_use]
    pub fn common(&self) -> &CommonSets {
        &self.common
    }
}
