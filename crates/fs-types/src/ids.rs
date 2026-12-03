//! `ObjectId`, `Revision`, `MediaType`, `FileRef`: how programs name an object, its state, a media type, a file.
//!
//! Pattern: Value object (plain data compared by value; no behaviour to hide). Same shape the first topic crates
//! used as stand-ins, so their code moves to these types unchanged.

use crate::types_capnp::BasicType;
use crate::{BasicValue, Reference, TypeProblem};

/// The id of an object: a `UUIDv7` (ADR 0027), 16 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(pub [u8; 16]);

impl BasicValue for ObjectId {
    const KIND: BasicType = BasicType::ObjectId;

    /// Reads the text of a `UUIDv7` with the `uuid` crate (`Uuid::try_parse`); the version digit must be 7. The
    /// canonical text is the hyphenated lower-case form.
    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let u = uuid::Uuid::try_parse(t).map_err(|_| TypeProblem::BadId)?;
        if u.get_version_num() != 7 {
            return Err(TypeProblem::BadId);
        }
        Ok(Self(*u.as_bytes()))
    }

    fn canonical(&self) -> String {
        uuid::Uuid::from_bytes(self.0).hyphenated().to_string()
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
