//! One facet as written in the data file.
//!
//! Pattern: Value Object – the facet's own part only (its parents are names; nothing is resolved here).

use crate::KindName;

/// A function set a facet joins: the name and the version of a row of `function-sets.txt` (fs-interfaces owns the list).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SetRef {
    name: String,
    version: u32,
}

impl SetRef {
    /// A set by name and version.
    #[must_use]
    pub fn new(name: impl Into<String>, version: u32) -> Self {
        Self {
            name: name.into(),
            version,
        }
    }

    /// The name of the set (`records.trash`).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The version of the set.
    #[must_use]
    pub fn version(&self) -> u32 {
        self.version
    }
}

/// One entry of the data file: a facet, or the sets an existing base kind adds.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FacetSheet {
    /// The name (a kind name: facets are kinds).
    pub kind: KindName,
    /// `true` for an abstract facet; `false` for an entry that only ADDS sets to an existing base kind.
    pub is_facet: bool,
    /// The parents, in the listed order.
    pub extends: Vec<KindName>,
    /// The sets joined.
    pub sets: Vec<SetRef>,
    /// The names of the sets a kind with this facet must NOT join (a guarantee).
    pub forbids: Vec<String>,
    /// The Audience word this facet imposes (the strictest of all wins where the words are ranked: fs-interfaces).
    pub audience: Option<String>,
    /// Capabilities the store must declare (an unknown name refuses the kind where the store contract is known).
    pub requires_store: Vec<String>,
}
