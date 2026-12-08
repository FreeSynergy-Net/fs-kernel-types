//! The text kind of [`Variants`]: a named text with all its languages.
//!
//! Pattern: Value Object that is the first Strategy of [`Variants`] – the name, and the languages inside.

use crate::{
    Coverage, Language, ObjectName, Required, Shown, Surroundings, Text, Translated, Variants,
};

/// Pattern: Value Object – one text with its name (`common.cancel`) and every language of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextObject<V = Text> {
    name: ObjectName,
    values: Translated<V>,
}

impl<V> TextObject<V> {
    /// The text of this name.
    #[must_use]
    pub fn new(name: ObjectName, values: Translated<V>) -> Self {
        Self { name, values }
    }

    /// All its languages (what goes on the wire as the AS2 language map).
    #[must_use]
    pub fn values(&self) -> &Translated<V> {
        &self.values
    }
}

impl<V: Send + Sync> Variants for TextObject<V> {
    type Value = V;
    type On = Language;

    fn name(&self) -> &ObjectName {
        &self.name
    }

    fn show(&self, around: &Surroundings) -> Shown<&V> {
        self.values.show(around.languages())
    }

    fn covers(&self, required: &Required) -> Coverage {
        self.values.covers(required.all())
    }
}
