//! Why a facet file or a kind's facets are refused.
//!
//! Pattern: Value Object – a code with the names it is about; for the author of a sheet (a developer), so no translation.

use crate::KindName;

/// A defect in the facet data or in the facets a kind extends.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FacetProblem {
    /// The data does not read as TOML or an entry has a wrong shape (what, where).
    Unreadable(String),
    /// A name that is no kind name.
    BadName(String),
    /// Two entries with one name.
    Duplicate(KindName),
    /// A kind or facet extends a name that is not an entry.
    UnknownParent {
        /// The child.
        kind: KindName,
        /// The name it extends.
        parent: KindName,
    },
    /// A facet that extends itself, directly or through others.
    Cycle(KindName),
    /// A kind joins a set that another of its facets forbids: both paths are named.
    Forbidden {
        /// The set.
        set: String,
        /// The path of facets (outermost first) that joins it.
        joined_by: Vec<KindName>,
        /// The path of facets that forbids it.
        forbidden_by: Vec<KindName>,
    },
}
