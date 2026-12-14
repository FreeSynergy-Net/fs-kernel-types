//! [`MediaRef`]: the name of ONE shared media object.
//!
//! Pattern: Value Object – a name, never bytes and never a path (R2): a work holds the NAME of the media object, the
//! media object holds the one reference to its stored bytes. It is not a [`Ref<K>`](super::Ref): the medium of the
//! answer says which component family resolves it.

use super::ObjectName;

/// Pattern: Value Object – the name of one shared media object (an `ImageObject`, `AudioObject`, `VideoObject` or a
/// [`Model`](crate::Model)). Two owners holding the same bytes hold two media objects with two names (T9).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaRef(ObjectName);

impl MediaRef {
    /// The reference to the media object of this name.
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

impl std::fmt::Display for MediaRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
