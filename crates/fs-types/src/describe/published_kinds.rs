//! `PublishedKinds`: kinds that exist elsewhere, already resolved.
//!
//! Pattern: Repository – the resolved parents a sheet may extend that are not in its own batch (fs-types' base kind,
//! other modules' catalogs at the version the caller pinned). Which version is pinned is the caller's business.

use super::{TypeDescription, TypeRegistry};
use crate::{CheckedName, KindName};

/// Pattern: Repository – kinds published elsewhere, always RESOLVED (a parent's own parents are already inside it).
pub trait PublishedKinds {
    /// The resolved description of the kind, if it is published.
    fn kind(&self, name: &KindName) -> Option<&TypeDescription>;
}

/// Pattern: Null Object – the kinds fs-types itself publishes. Today none; the base kind `Object` joins in a later package.
#[derive(Clone, Copy, Debug, Default)]
pub struct BaseKinds;

impl PublishedKinds for BaseKinds {
    fn kind(&self, _name: &KindName) -> Option<&TypeDescription> {
        None
    }
}

impl PublishedKinds for TypeRegistry {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        self.get(name.as_str())
    }
}
