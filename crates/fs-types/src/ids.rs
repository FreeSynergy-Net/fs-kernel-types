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

    /// Reads the hyphenated text (`8-4-4-4-12` hex digits, either case) of a `UUIDv7`: the version digit must be 7.
    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let b = t.as_bytes();
        if b.len() != 36 || [8, 13, 18, 23].iter().any(|&i| b[i] != b'-') {
            return Err(TypeProblem::BadId);
        }
        let mut out = [0u8; 16];
        let mut nibbles = b
            .iter()
            .filter(|&&c| c != b'-')
            .map(|&c| char::from(c).to_digit(16));
        for byte in &mut out {
            let hi = nibbles.next().flatten().ok_or(TypeProblem::BadId)?;
            let lo = nibbles.next().flatten().ok_or(TypeProblem::BadId)?;
            *byte = u8::try_from(hi * 16 + lo).map_err(|_| TypeProblem::BadId)?;
        }
        if out[6] >> 4 != 7 {
            return Err(TypeProblem::BadId);
        }
        Ok(Self(out))
    }

    fn canonical(&self) -> String {
        use std::fmt::Write;
        let mut s = String::with_capacity(36);
        for (i, byte) in self.0.iter().enumerate() {
            if matches!(i, 4 | 6 | 8 | 10) {
                s.push('-');
            }
            let _ = write!(s, "{byte:02x}");
        }
        s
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
