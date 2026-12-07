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

/// The state of a row for compare-and-set; rises with every write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(pub u64);

/// A media type (IANA), as written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MediaType(pub String);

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
