//! [`Medium`]: the form a variant takes, an [`Axis`] that never substitutes another form.
//!
//! Pattern: Strategy (an Axis) – the form of a variant (`picture-2d`, `model-3d`, `vector-2d`, `sound`, `video` …);
//! never substitutes another form. NOT a [`MediaType`](crate::MediaType): a medium says WHAT KIND of thing a viewer
//! wants (a picture, a sound); the IANA media type says how the bytes are written (`image/png`).

use super::{Axis, Chain, Surroundings, WhenMissing};
use crate::{CheckedName, MediumName, TypeProblem};

/// Pattern: Value Object – one medium, by its checked name. The entries (which names exist, which media kit each
/// resolves to) are DATA, see [`MediaCatalog`](super::MediaCatalog); a new medium is a new entry, no code.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Medium(MediumName);

impl Medium {
    /// The medium called `written`.
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character`: it has not the form of a medium name.
    pub fn parse(written: &str) -> Result<Self, TypeProblem> {
        MediumName::parse(written).map(Self)
    }

    /// The name of the medium.
    #[must_use]
    pub fn name(&self) -> &MediumName {
        &self.0
    }
}

impl From<MediumName> for Medium {
    fn from(name: MediumName) -> Self {
        Self(name)
    }
}

impl std::fmt::Display for Medium {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// A medium has no wider form and no default: the view tells what it wants (M19); a missing medium shows nothing (M18).
impl Axis for Medium {
    fn wider(&self) -> Option<Self> {
        None
    }

    fn unsaid() -> Option<Self> {
        None
    }

    fn wanted(around: &Surroundings) -> &Chain<Self> {
        around.media()
    }

    fn when_missing() -> WhenMissing {
        WhenMissing::ShowNothing
    }
}
