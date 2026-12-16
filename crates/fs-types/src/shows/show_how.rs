//! [`ShowHow`]: the reader of a [`super::Shows`] value.
//!
//! Pattern: Context Object – built once by the host from the settings, handed to every `show`, replaced (never
//! changed) when a setting changes. An object never reads settings.

use std::sync::Arc;

use super::{Formats, NeutralFormats, ShowLength};
use crate::Language;

/// Pattern: Context Object – language, length and the [`Formats`] port of one reader.
#[derive(Clone)]
pub struct ShowHow {
    language: Language,
    length: ShowLength,
    formats: Arc<dyn Formats>,
}

impl ShowHow {
    /// This language and length, answered by these formats.
    #[must_use]
    pub fn new(language: Language, length: ShowLength, formats: Arc<dyn Formats>) -> Self {
        Self {
            language,
            length,
            formats,
        }
    }

    /// This language, short, answered by [`NeutralFormats`] (the canonical text for everyone).
    #[must_use]
    pub fn neutral(language: Language) -> Self {
        Self::new(language, ShowLength::Short, Arc::new(NeutralFormats))
    }

    /// The same reader, with this length.
    #[must_use]
    pub fn with_length(&self, length: ShowLength) -> Self {
        Self {
            length,
            ..self.clone()
        }
    }

    /// The reader's language.
    #[must_use]
    pub fn language(&self) -> &Language {
        &self.language
    }

    /// How much is shown.
    #[must_use]
    pub fn length(&self) -> ShowLength {
        self.length
    }

    /// The locale rules.
    #[must_use]
    pub fn formats(&self) -> &dyn Formats {
        &*self.formats
    }
}

impl std::fmt::Debug for ShowHow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShowHow")
            .field("language", &self.language)
            .field("length", &self.length)
            .finish_non_exhaustive()
    }
}
