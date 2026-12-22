//! `Provenance`: where a fact came from.
//!
//! Pattern: Value Object - a set of four origins, open to growth; a place is kept
//! only for the origins that have one, so "a connection from nowhere" cannot be built. (PROV-O calls the idea
//! provenance; a `Claim`, an import and a profile filter all say it the same way.)

use crate::Reference;

/// How a fact reached us. A set that can grow (an import from a catalog, a derivation by a program), so it is
/// `#[non_exhaustive]`: a reader outside this crate always has a fallback arm.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    /// Delivered over a connection (the place is the connection).
    Connection,
    /// Read from a file (the place is the file).
    File,
    /// Made by the person themselves; there is no other place.
    MadeByMe,
    /// Came with joining a group (the place is the group).
    GroupJoin,
}

/// Pattern: Value Object - where a fact came from: an [`Origin`] and, except for [`Origin::MadeByMe`], the IRI of the
/// place it came from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Provenance {
    origin: Origin,
    place: Option<Reference>,
}

impl Provenance {
    /// Came over the connection `place`.
    #[must_use]
    pub fn connection(place: Reference) -> Self {
        Self::at(Origin::Connection, place)
    }

    /// Was read from the file `place`.
    #[must_use]
    pub fn file(place: Reference) -> Self {
        Self::at(Origin::File, place)
    }

    /// Came with joining the group `place`.
    #[must_use]
    pub fn group_join(place: Reference) -> Self {
        Self::at(Origin::GroupJoin, place)
    }

    /// Was made by the person themselves.
    #[must_use]
    pub fn made_by_me() -> Self {
        Self {
            origin: Origin::MadeByMe,
            place: None,
        }
    }

    pub(crate) fn at(origin: Origin, place: Reference) -> Self {
        Self {
            origin,
            place: Some(place),
        }
    }

    /// How the fact reached us.
    #[must_use]
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// The place it came from; `None` exactly for [`Origin::MadeByMe`].
    #[must_use]
    pub fn place(&self) -> Option<&Reference> {
        self.place.as_ref()
    }
}
