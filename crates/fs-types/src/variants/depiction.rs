//! The media of one thing: one shared media object per medium.
//!
//! Pattern: Strategy (a kind of the released [`Variants`]) – one thing's media, one per [`Medium`]. Only the most wanted
//! medium is asked: a missing one is `Missing`, never another form (a picture is not a model).

use super::{
    Axis, Coverage, MediaRef, Medium, ObjectName, Required, Shown, Surroundings, Variants,
};

/// Pattern: Strategy (a kind of [`Variants`]) – the media of one thing: its name and, per [`Medium`], the name of the
/// shared media object. Nested forms (a picture in two languages) live INSIDE the media object, which is itself a kind
/// of `Variants` over its own axis; never a pair axis here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Depiction {
    name: ObjectName,
    media: Vec<(Medium, MediaRef)>,
}

impl Depiction {
    /// A depiction of this name with no media yet.
    #[must_use]
    pub fn new(name: ObjectName) -> Self {
        Self {
            name,
            media: Vec::new(),
        }
    }

    /// The same depiction with `media` in this `medium`; an earlier one of that medium is replaced.
    #[must_use]
    pub fn with(mut self, medium: Medium, media: MediaRef) -> Self {
        self.media.retain(|(have, _)| *have != medium);
        self.media.push((medium, media));
        self
    }

    /// The media it has, as (medium, shared media object).
    pub fn media(&self) -> impl Iterator<Item = (&Medium, &MediaRef)> {
        self.media.iter().map(|(medium, media)| (medium, media))
    }
}

impl Variants for Depiction {
    type Value = MediaRef;
    type On = Medium;

    fn name(&self) -> &ObjectName {
        &self.name
    }

    fn show(&self, around: &Surroundings) -> Shown<&MediaRef, Medium> {
        let Some(wanted) = Medium::wanted(around).wanted().first() else {
            return Shown::missing();
        };
        self.media
            .iter()
            .find(|(have, _)| have == wanted)
            .map_or_else(Shown::missing, |(have, media)| {
                Shown::exact(media, have.clone())
            })
    }

    fn covers(&self, required: &Required<Medium>) -> Coverage<Medium> {
        let lacking = required
            .all()
            .iter()
            .filter(|need| self.media.iter().all(|(have, _)| have != *need))
            .cloned()
            .collect();
        Coverage::lacking(lacking)
    }
}
