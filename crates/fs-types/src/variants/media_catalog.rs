//! [`MediaCatalog`]: which media exist and which media kit each resolves to.
//!
//! Pattern: Registry – entries are DATA (a name and the kind it resolves to); the entries of this crate are the
//! default data ([`MEDIUM_ENTRIES`]), a program adds its own by [`MediaCatalog::with`]; a new medium is a new entry,
//! no code. Until the generic data-entry registry exists (card), the entries are a plain catalog list.

use std::collections::BTreeMap;

use super::Medium;
use crate::{CheckedName, KindName, TypeProblem};

/// The default entries: (medium, the kind it resolves to). `picture-2d` and `vector-2d` resolve to `ImageObject`,
/// `sound` to `AudioObject`, `video` to `VideoObject`, `model-3d` to the value type `Model` (a name here, the type is
/// [`Model`](crate::Model)).
pub const MEDIUM_ENTRIES: &[(&str, &str)] = &[
    ("picture-2d", "ImageObject"),
    ("vector-2d", "ImageObject"),
    ("model-3d", "Model"),
    ("sound", "AudioObject"),
    ("video", "VideoObject"),
];

/// Pattern: Value Object – one entry: a medium and the media kit (kind) it resolves to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediumEntry {
    medium: Medium,
    kit: KindName,
}

impl MediumEntry {
    /// An entry from its two names as written in the data.
    ///
    /// # Errors
    /// The problem of the medium name or of the kind name.
    pub fn parse(medium: &str, kit: &str) -> Result<Self, TypeProblem> {
        Ok(Self {
            medium: Medium::parse(medium)?,
            kit: KindName::parse(kit)?,
        })
    }

    /// The medium.
    #[must_use]
    pub fn medium(&self) -> &Medium {
        &self.medium
    }

    /// The media kit it resolves to.
    #[must_use]
    pub fn kit(&self) -> &KindName {
        &self.kit
    }
}

/// Pattern: Registry – the media by name; a medium it does not know answers `None`, never a crash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaCatalog(BTreeMap<Medium, KindName>);

impl MediaCatalog {
    /// The entries of [`MEDIUM_ENTRIES`].
    ///
    /// # Panics
    /// Never: the default data passes the checks (a test proves it).
    #[must_use]
    pub fn standard() -> Self {
        MEDIUM_ENTRIES
            .iter()
            .fold(Self(BTreeMap::new()), |all, (medium, kit)| {
                all.with(MediumEntry::parse(medium, kit).expect("the default entries are valid"))
            })
    }

    /// With one more entry; an entry of the same medium replaces the old one.
    #[must_use]
    pub fn with(mut self, entry: MediumEntry) -> Self {
        self.0.insert(entry.medium, entry.kit);
        self
    }

    /// The media kit the medium resolves to.
    #[must_use]
    pub fn kit_of(&self, medium: &Medium) -> Option<&KindName> {
        self.0.get(medium)
    }
}
