//! What a viewer is surrounded by.
//!
//! Pattern: Context Object – built once, handed to every answer, replaced (never changed) when a setting changes.

use super::{Chain, CommonSets, LanguageChain, Medium};

/// Pattern: Context Object – one chain per axis plus the shared sets. A new axis (theme, scale) is a new field.
#[derive(Clone, Debug)]
pub struct Surroundings {
    languages: LanguageChain,
    media: Chain<Medium>,
    common: CommonSets,
}

impl Surroundings {
    /// These languages and these shared sets; no medium is wanted (the view tells, see [`Self::with_media`]).
    #[must_use]
    pub fn new(languages: LanguageChain, common: CommonSets) -> Self {
        Self {
            languages,
            media: Chain::new(Vec::new()),
            common,
        }
    }

    /// The same surroundings, wanting these media (most wanted first).
    #[must_use]
    pub fn with_media(mut self, media: Chain<Medium>) -> Self {
        self.media = media;
        self
    }

    /// The reader's languages.
    #[must_use]
    pub fn languages(&self) -> &LanguageChain {
        &self.languages
    }

    /// The media the viewer wants; empty when the view has not said.
    #[must_use]
    pub fn media(&self) -> &Chain<Medium> {
        &self.media
    }

    /// The shared sets.
    #[must_use]
    pub fn common(&self) -> &CommonSets {
        &self.common
    }
}
