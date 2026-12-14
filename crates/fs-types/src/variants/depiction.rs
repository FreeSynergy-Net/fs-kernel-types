//! [`Depiction`]: the media of one work, one per medium.
//!
//! Pattern: Strategy (a kind of the released Variants) – one thing's media, one per Medium. A 2D gallery asks
//! `picture-2d`, a player `video`, a 3D room `model-3d`, all from the same work; a missing medium shows nothing.

use super::{Coverage, MediaRef, Medium, ObjectName, Required, Shown, Surroundings, Variants};
use std::collections::BTreeMap;

/// The medium is given twice: a depiction holds one media object per medium.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateMedium(pub Medium);

impl std::fmt::Display for DuplicateMedium {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "depiction.duplicate-medium {}", self.0)
    }
}

impl std::error::Error for DuplicateMedium {}

/// Pattern: Strategy (a kind of [`Variants`]) – the media of one work: its name and, per [`Medium`], the NAME of the
/// media object ([`MediaRef`]). It never holds bytes or a path (R2). `ShowNothing`: only the most wanted medium answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Depiction {
    name: ObjectName,
    forms: BTreeMap<Medium, MediaRef>,
}

impl Depiction {
    /// A depiction of this name with these forms.
    ///
    /// # Errors
    /// [`DuplicateMedium`]: a medium is named twice (nothing is replaced silently).
    pub fn new(name: ObjectName, forms: Vec<(Medium, MediaRef)>) -> Result<Self, DuplicateMedium> {
        let mut held = BTreeMap::new();
        for (medium, media) in forms {
            if held.contains_key(&medium) {
                return Err(DuplicateMedium(medium));
            }
            held.insert(medium, media);
        }
        Ok(Self { name, forms: held })
    }

    /// The media this depiction has, in medium order.
    pub fn media(&self) -> impl Iterator<Item = &Medium> {
        self.forms.keys()
    }
}

impl Variants for Depiction {
    type Value = MediaRef;
    type On = Medium;

    fn name(&self) -> &ObjectName {
        &self.name
    }

    /// The most wanted medium only: a viewer that wants a picture is never given a sound (M18).
    fn show(&self, around: &Surroundings) -> Shown<&MediaRef, Medium> {
        let Some(wanted) = around.media().wanted().first() else {
            return Shown::missing();
        };
        match self.forms.get_key_value(wanted) {
            Some((on, media)) => Shown::exact(media, on.clone()),
            None => Shown::missing(),
        }
    }

    fn covers(&self, required: &Required<Medium>) -> Coverage<Medium> {
        Coverage::lacking(
            required
                .all()
                .iter()
                .filter(|medium| !self.forms.contains_key(*medium))
                .cloned()
                .collect(),
        )
    }
}
