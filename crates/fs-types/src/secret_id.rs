//! `SecretId`: the reference a module keeps instead of a secret.
//!
//! Pattern: Newtype – ein Verweis, der nichts über den Wert verrät. (Newtype over [`ObjectId`], the one `UUIDv7` type of this
//! crate; no second uuid type.)
//!
//! It stands next to [`Secret`](crate::Secret), it does not replace it: a module row, a contract field, a log line hold a
//! `SecretId` (what to ask for); only the vault hands out the value, and in memory the value lives in a `Secret<T>`. A
//! `SecretId` says nothing about the value: it is random, so `Debug` and `Display` print only the id, never a value.
//! It has no `serde` form here; on the wire it is the capnp struct `SecretId { id :Uuid }` of `vault.capnp`.

use std::fmt;

use crate::ObjectId;

/// The id of a vault entry.
///
/// ```
/// let id = fs_kernel_types::SecretId::new(fs_kernel_types::ObjectId([0xab; 16]));
/// assert_eq!(id.to_string(), "abababab-abab-abab-abab-abababababab");
/// assert_eq!(format!("{id:?}"), "SecretId(abababab-abab-abab-abab-abababababab)");
/// assert_eq!(id.object_id(), fs_kernel_types::ObjectId([0xab; 16]));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SecretId(ObjectId);

impl SecretId {
    /// Wrap an id.
    #[must_use]
    pub const fn new(id: ObjectId) -> Self {
        Self(id)
    }

    /// The `UUIDv7` as bytes.
    #[must_use]
    pub const fn object_id(self) -> ObjectId {
        self.0
    }
}

impl From<ObjectId> for SecretId {
    fn from(id: ObjectId) -> Self {
        Self(id)
    }
}

impl fmt::Display for SecretId {
    /// The canonical 8-4-4-4-12 form (RFC 9562), lower case.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, byte) in self.0.0.iter().enumerate() {
            if matches!(i, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for SecretId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SecretId({self})")
    }
}
