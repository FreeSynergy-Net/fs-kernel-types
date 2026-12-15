//! `PublishedKinds`: kinds that exist elsewhere, already resolved.
//!
//! Pattern: Repository – the resolved parents a sheet may extend that are not in its own batch (fs-types' base kind,
//! other modules' catalogs at the version the caller pinned). Which version is pinned is the caller's business.

use super::{TypeDescription, TypeRegistry, derived_kinds, object_kind, profile_kind};
use crate::{CheckedName, KindName};

/// Pattern: Repository – kinds published elsewhere, always RESOLVED (a parent's own parents are already inside it).
pub trait PublishedKinds {
    /// The resolved description of the kind, if it is published.
    fn kind(&self, name: &KindName) -> Option<&TypeDescription>;
}

/// Pattern: Null Object root – the kinds fs-types itself publishes: the base kind `Object` (fields `id`, `published`,
/// `updated`, all read-only, no commands), defined once in `kit::OBJECT`, and the derived `CreativeWork`, `Document`, `Page` (each extends the one before;
/// fields of `kit::CREATIVE_WORK`, `kit::DOCUMENT`) and the media kinds `MediaObject` (extends `CreativeWork`),
/// `ImageObject`, `AudioObject`, `VideoObject` (each extends `MediaObject`; fields of `kit::MEDIA_OBJECT` and so on); the set only grows. Beside them the base kind
/// `Profile` (extends `Object`, single lineage, nothing of its own); the sorts of profile are published by their owners.
#[derive(Clone, Copy, Debug, Default)]
pub struct BaseKinds;

impl PublishedKinds for BaseKinds {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        if *name == KindName::object() {
            Some(object_kind::object())
        } else if *name == KindName::profile() {
            Some(profile_kind::profile())
        } else {
            derived_kinds::derived(name)
        }
    }
}

impl PublishedKinds for TypeRegistry {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        self.get(name.as_str())
    }
}
