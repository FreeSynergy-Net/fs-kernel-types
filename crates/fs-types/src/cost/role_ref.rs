//! `RoleRef`: the reference to one role a cost may be split by.
//!
//! Pattern: Value Object – a reference to one role (Taiga-style points per role); it holds the IRI of the role and nothing
//! else. The same shape as [`PersonProfileRef`](crate::PersonProfileRef).

use crate::Reference;

/// A reference to one role.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RoleRef(Reference);

impl RoleRef {
    /// The reference to the role with this IRI.
    #[must_use]
    pub fn new(id: Reference) -> Self {
        Self(id)
    }

    /// The IRI of the role.
    #[must_use]
    pub fn id(&self) -> &Reference {
        &self.0
    }
}
