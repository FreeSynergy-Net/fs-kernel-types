//! `PersonArt`, `PersonRef`, `Attendee`, `ContactAddress`: how a human is named in data (ADR 0085 section 3).
//!
//! Pattern: Value object. A person is always a reference to the person, never a free name; an address (mail, phone)
//! is how to reach someone and is not an identity.

use crate::{BasicValue, ObjectId, Reference, TypeProblem};

/// The kind of what a person reference points at, AS2 names. A cache: when it differs from the target, the target
/// counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PersonArt {
    /// A profile of a person.
    Profile,
    /// A person.
    Person,
    /// A group.
    Group,
    /// An organisation.
    Organization,
}

/// The words of [`PersonArt`] in the order of the enum (the choice list of the person-reference kit).
pub const PERSON_ART_WORDS: &[&str] = &["profile", "person", "group", "organization"];

impl PersonArt {
    /// The word of this kind, one of [`PERSON_ART_WORDS`].
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Profile => PERSON_ART_WORDS[0],
            Self::Person => PERSON_ART_WORDS[1],
            Self::Group => PERSON_ART_WORDS[2],
            Self::Organization => PERSON_ART_WORDS[3],
        }
    }

    /// The kind of a word, the reverse of [`Self::word`]. `None` for every other word: the reader refuses it and never
    /// takes another kind in its place.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Profile, Self::Person, Self::Group, Self::Organization]
            .into_iter()
            .find(|art| art.word() == word)
    }
}

/// A reference to a person. `abzug` only for issued documents (a booking), otherwise `None`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PersonRef {
    /// The IRI of the person (a `Reference`: `urn:uuid:…` locally, `https://…` for a foreign actor).
    pub id: Reference,
    /// What the target is.
    pub art: PersonArt,
    /// The frozen copy of the person's data at issue time, where a document demands one.
    pub abzug: Option<ObjectId>,
}

/// Who or what takes part in an appointment: a person, or a resource or a place that can be booked.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Attendee {
    /// A human actor.
    Actor(PersonRef),
    /// A resource (a projector, a car).
    Resource(Reference),
    /// A place (a room).
    Location(Reference),
}

/// How to reach a human: any absolute URI (RFC 9553 section 1.4.4: a phone `number`, an online service `uri`, a resource
/// `uri` take "a URI", any scheme: `mailto:`, `tel:`, `xmpp:`, `sip:`, `matrix:`, `https:`, `webcal:`, `ldap:`, `irc:` ...),
/// kept as written, except the schemes a link may not have (`javascript:`, `vbscript:`, `data:`: `UnsafeScheme`; the
/// one list of [`crate::Link`], see `iri.rs`). Not a person id (ADR 0085 section 3).
/// Search compares scheme and domain without case (the provider's rule), the value is never rewritten. Called
/// `Address` by the first topic crates; here that name is the postal address of `address.rs`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ContactAddress(String);

impl ContactAddress {
    /// The scheme in lower case (`mailto`, `tel` …).
    #[must_use]
    pub fn scheme(&self) -> String {
        self.0
            .split_once(':')
            .map(|(s, _)| s.to_ascii_lowercase())
            .unwrap_or_default()
    }

    /// Read an address.
    ///
    /// # Errors
    /// The problem of [`Reference`] for a text that is no absolute IRI; `UnsafeScheme` for a scheme a link may not have.
    pub fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let text = Reference::parse(typed)?.canonical();
        crate::iri::checked_for_link(&text)?;
        Ok(Self(text))
    }

    /// The address as written.
    #[must_use]
    pub fn canonical(&self) -> String {
        self.0.clone()
    }
}
