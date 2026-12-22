//! What a kind gets from the facets it extends.
//!
//! Pattern: Value Object – the union, resolved once; the reader of a sheet takes it and joins the sets, applies the restrictions.

use super::SetRef;

/// The union of every facet a kind extends (each set once, at its highest version).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ResolvedFacets {
    /// The sets joined, sorted by name; a set two facets join is here once.
    pub sets: Vec<SetRef>,
    /// The set names the kind must not join beyond these (the union of every `forbids`).
    pub forbids: Vec<String>,
    /// Every Audience word the facets impose; the strictest wins where the words are ranked (fs-interfaces).
    pub audience: Vec<String>,
    /// The store capabilities the kind needs.
    pub requires_store: Vec<String>,
}

impl ResolvedFacets {
    /// Whether the kind joins the set `name` through its facets.
    #[must_use]
    pub fn joins(&self, name: &str) -> bool {
        self.sets.iter().any(|s| s.name() == name)
    }
}
