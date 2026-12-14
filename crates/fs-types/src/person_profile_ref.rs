//! `PersonProfileRef`: the reference to one person profile.
//!
//! Pattern: Value Object – a reference to one person profile; never says whose it is. It holds the IRI of the profile
//! and nothing else: no owner, no template, no link to the account behind it. (Not `ProfileRef`: that name is the key of
//! a settings-store profile in `fs-interfaces`.)

use crate::Reference;

/// A reference to one person profile (what someone shows), never to the person's account.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersonProfileRef(Reference);

impl PersonProfileRef {
    /// The reference to the profile with this IRI.
    #[must_use]
    pub fn new(id: Reference) -> Self {
        Self(id)
    }

    /// The IRI of the profile.
    #[must_use]
    pub fn id(&self) -> &Reference {
        &self.0
    }
}
