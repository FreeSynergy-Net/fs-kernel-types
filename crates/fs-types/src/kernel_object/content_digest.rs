//! `ContentDigest`: the digest of a kernel object's content, a type of its own.
//!
//! Pattern: Value Object - exactly 32 bytes, compared by value. It is NOT a [`super::Fingerprint`] (a key fingerprint):
//! the two never convert into each other, so a digest can never be mistaken for a key.

/// The length of a [`ContentDigest`] in bytes (SHA-256 sized).
pub const CONTENT_DIGEST_LEN: usize = 32;

/// Pattern: Value Object - the digest of the content of one kernel object (or of a whole set), exactly
/// [`CONTENT_DIGEST_LEN`] bytes, shown as lower-case hex. No `Default`, no conversion from or to a `Fingerprint`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentDigest {
    bytes: [u8; CONTENT_DIGEST_LEN],
}

impl ContentDigest {
    /// The digest of exactly these 32 bytes (the length is checked by the type).
    #[must_use]
    pub const fn from_bytes(bytes: [u8; CONTENT_DIGEST_LEN]) -> Self {
        Self { bytes }
    }

    /// The bytes, for the outer edge (wire, a compare in a crate above).
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; CONTENT_DIGEST_LEN] {
        &self.bytes
    }
}

impl std::fmt::Display for ContentDigest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.bytes.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl std::fmt::Debug for ContentDigest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ContentDigest({self})")
    }
}
