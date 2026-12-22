//! `ObjectId`, `Revision`, `MediaType`, `FileRef`: how programs name an object, its state, a media type, a file.
//!
//! Pattern: Value object (plain data compared by value; no behaviour to hide). Same shape the first topic crates
//! used as stand-ins, so their code moves to these types unchanged.
//!
//! `ObjectId` is the ONE id of an object of the family. Features: `serde` (the form of `uuid::Uuid`: hyphenated
//! text, 16 bytes in a binary format) and `v7` (`ObjectId::new`, which needs a clock and randomness).

use crate::types_capnp::BasicType;
use crate::{BasicValue, Reference, TypeProblem};

/// The id of an object: a `UUIDv7` (ADR 0027), 16 bytes. `new`, `from_uuid` and reading text make only version 7;
/// the public field and `Deserialize` do not check the version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(pub [u8; 16]);

impl ObjectId {
    /// The id of a `UUID`; only version 7 is accepted (ADR 0027).
    ///
    /// # Errors
    /// [`TypeProblem::BadId`] for any other version.
    pub fn from_uuid(uuid: uuid::Uuid) -> Result<Self, TypeProblem> {
        if uuid.get_version_num() != 7 {
            return Err(TypeProblem::BadId);
        }
        Ok(Self(*uuid.as_bytes()))
    }

    /// The same 16 bytes as a `UUID`.
    #[must_use]
    pub const fn as_uuid(&self) -> uuid::Uuid {
        uuid::Uuid::from_bytes(self.0)
    }

    /// A fresh, time-ordered id.
    #[cfg(feature = "v7")]
    #[must_use]
    // No `Default`: a derive or `unwrap_or_default` would silently invent an identity.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(*uuid::Uuid::now_v7().as_bytes())
    }
}

/// The hyphenated lower-case text.
impl std::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.as_uuid().hyphenated(), f)
    }
}

/// Reads the text forms of the `uuid` crate (also `urn:uuid:`); version 7 only. Typed input goes through
/// [`BasicValue::parse`], which trims and tells an empty text apart.
impl std::str::FromStr for ObjectId {
    type Err = TypeProblem;

    fn from_str(text: &str) -> Result<Self, TypeProblem> {
        uuid::Uuid::try_parse(text)
            .map_err(|_| TypeProblem::BadId)
            .and_then(Self::from_uuid)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ObjectId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_uuid().serialize(serializer)
    }
}

/// Reads what was stored, of any `UUID` version (as `fs-object-model` does today): the version rule is the
/// constructor's, and a stored row must not become unreadable by this type.
#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ObjectId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        uuid::Uuid::deserialize(deserializer).map(|u| Self(*u.as_bytes()))
    }
}

impl BasicValue for ObjectId {
    const KIND: BasicType = BasicType::ObjectId;

    /// Reads the text of a `UUIDv7` with the `uuid` crate (`Uuid::try_parse`); the version digit must be 7. The
    /// canonical text is the hyphenated lower-case form.
    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        t.parse()
    }

    fn canonical(&self) -> String {
        self.to_string()
    }
}

/// The state of a row for compare-and-set; rises with every write. Make it with [`Revision::read`] (the number a reader saw),
/// give the next with [`Revision::next`], hand the number on with [`Revision::number`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(
    #[deprecated(
        since = "0.2.1",
        note = "use `Revision::read` and `Revision::number`; the field becomes private at the next breaking release"
    )]
    pub u64,
);

#[allow(deprecated)] // the one place that still names the field
impl Revision {
    /// The revision a number on the wire says.
    #[must_use]
    pub const fn read(number: u64) -> Self {
        Self(number)
    }

    /// The number, for the wire.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }

    /// The revision after one more write; `None` at the highest number: a write is REFUSED then, never wrapped or saturated
    /// (two writes with one revision would be a lost update).
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(n) => Some(Self(n)),
            None => None,
        }
    }
}

/// A media type (IANA), the ONE of the family. Make it with [`MediaType::new`] (checked, folded to lower case, parameters left
/// out); the public text field is the older door and takes anything as written (deprecated by use: new code goes through `new`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaType(pub String);

impl MediaType {
    /// Reads `type/subtype`; upper case is folded, anything after a `;` (parameters) is left out. `None` when one of the two names
    /// is empty, too long or has a character RFC 6838 section 4.2 does not allow (a letter or digit first, then letters, digits and
    /// `! # $ & - ^ _ . +`; at most 127 characters each).
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let bare = text.split(';').next()?.trim().to_ascii_lowercase();
        let (kind, subtype) = bare.split_once('/')?;
        (restricted(kind) && restricted(subtype)).then_some(Self(bare))
    }

    /// The type an address scheme is looked up under (`webcal` gives `x-scheme-handler/webcal`), as the freedesktop specifications
    /// name it: a scheme is looked up like a media type, there is no second key.
    #[must_use]
    pub fn of_scheme(scheme: &str) -> Option<Self> {
        Self::new(&format!("x-scheme-handler/{scheme}"))
    }

    /// The whole name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The part before the `/` (`text`).
    #[must_use]
    pub fn kind(&self) -> &str {
        self.0.split_once('/').map_or("", |(kind, _)| kind)
    }

    /// The part after the `/` (`markdown`).
    #[must_use]
    pub fn subtype(&self) -> &str {
        self.0.split_once('/').map_or("", |(_, subtype)| subtype)
    }
}

impl std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn restricted(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && name.len() <= 127
        && chars.all(|c| c.is_ascii_alphanumeric() || "!#$&-^_.+".contains(c))
}

/// A file in `fs-files` with its checksum (ADR 0086, addendum).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FileRef {
    /// Where the file is.
    pub iri: Reference,
    /// SHA-256 of its bytes.
    pub sha256: [u8; 32],
    /// What it is.
    pub media_type: MediaType,
}
