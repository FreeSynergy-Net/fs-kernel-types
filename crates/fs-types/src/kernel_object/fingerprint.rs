//! `Fingerprint` and `Anchor`: the trust anchor as opaque bytes.
//!
//! Pattern: Value Object - compared by value, no arithmetic. Nothing here verifies a signature or rotates a key.

use crate::TypeProblem;

/// Pattern: Value Object - opaque, non-empty bytes (a key fingerprint or a digest). Shown as lower-case hex. No `Default`,
/// no arithmetic, no ordering of meaning.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Fingerprint {
    bytes: Vec<u8>,
}

impl Fingerprint {
    /// The fingerprint of `bytes`, kept as given.
    ///
    /// # Errors
    /// `Empty`: no bytes.
    pub fn new(bytes: &[u8]) -> Result<Self, TypeProblem> {
        if bytes.is_empty() {
            Err(TypeProblem::Empty)
        } else {
            Ok(Self {
                bytes: bytes.to_vec(),
            })
        }
    }

    /// The bytes, for the outer edge (wire, a signature check in a crate above).
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl std::fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.bytes.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl std::fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Fingerprint({self})")
    }
}

/// Pattern: Value Object - the compiled trust anchor of the kernel publisher: the primary fingerprint and the second
/// offline key that may co-sign a handover. `second_key: None` means that NO handover is possible and the anchor changes
/// only with a kernel release; it never means "any key". There is no function here that rotates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    /// The kernel publisher's key fingerprint.
    pub primary: Fingerprint,
    /// The second offline key, or none: then rotation is by a kernel release only.
    pub second_key: Option<Fingerprint>,
}

impl Anchor {
    /// True only for exactly the primary or the second fingerprint; any other key, and every key when none matches, is
    /// no anchor key.
    #[must_use]
    pub fn is_anchor_key(&self, key: &Fingerprint) -> bool {
        *key == self.primary || self.second_key.as_ref() == Some(key)
    }

    /// True when a second offline key is compiled in, so a co-signed handover could exist.
    #[must_use]
    pub fn has_second_key(&self) -> bool {
        self.second_key.is_some()
    }
}
