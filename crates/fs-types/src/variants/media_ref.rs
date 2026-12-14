//! The name of ONE shared media object.
//!
//! Pattern: Value Object – a name, never a copy of the media (define once, refer everywhere). It is not `Ref<K>`: that is
//! typed to ONE kind, a medium is the kind of the object behind it (the `Shown` answer's [`Medium`](super::Medium) says
//! which component family resolves it).

use super::ObjectName;

/// Pattern: Value Object – the name of one shared media object (`picture.chair-front`, `model.chair`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MediaRef(ObjectName);

impl MediaRef {
    /// A reference to the media object of this name.
    #[must_use]
    pub fn new(name: ObjectName) -> Self {
        Self(name)
    }

    /// The name of the media object.
    #[must_use]
    pub fn name(&self) -> &ObjectName {
        &self.0
    }
}
