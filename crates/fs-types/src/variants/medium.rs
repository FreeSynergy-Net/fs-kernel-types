//! The form a variant takes: a picture, a 3D model, later a sound.
//!
//! Pattern: Strategy (an [`Axis`]) – the form of a variant (`picture-2d`, `model-3d` …); never substitutes another form.
//! Not the IANA `MediaType` (what the bytes are) and not the UI `Form`: a medium says which component FAMILY draws it.

use super::{Axis, Chain, Surroundings, WhenMissing};
use crate::{CheckedName, TypeProblem};

/// The longest name of a medium, in bytes.
pub const MEDIUM_NAME_MAX: usize = 32;

/// Pattern: Value Object under the Layer Supertype [`CheckedName`] – the name of a medium (`picture-2d`): 1 to
/// [`MEDIUM_NAME_MAX`] bytes of lower-case ASCII letters and digits with single `-` inside, the first a letter. The
/// entries themselves are data of a catalog, not code.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediumName(String);

impl CheckedName for MediumName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > MEDIUM_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if !first.is_ascii_lowercase()
            || !text.bytes().all(inside)
            || text.ends_with('-')
            || text.contains("--")
        {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for MediumName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Strategy (an [`Axis`]) – the form of a variant. It has no wider value and no default: the view tells what it
/// wants, and a thing without that form shows nothing (never another form).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Medium(MediumName);

impl Medium {
    /// The medium of this name.
    #[must_use]
    pub fn new(name: MediumName) -> Self {
        Self(name)
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &MediumName {
        &self.0
    }
}

impl std::fmt::Display for Medium {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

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
