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
    /// These languages and these shared sets.
    #[must_use]
    pub fn new(languages: LanguageChain, common: CommonSets) -> Self {
        Self {
            languages,
            media: Chain::new(Vec::new()),
            common,
        }
    }

    /// The same surroundings that also want these media (`picture-2d`, `model-3d`), most wanted first. The view tells what
    /// it wants; without this call the chain is empty.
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

    /// The media the view wants (empty when it says nothing).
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
