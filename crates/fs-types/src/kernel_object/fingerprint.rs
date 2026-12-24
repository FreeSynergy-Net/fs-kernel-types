//! `Fingerprint` and `Anchor`: the trust anchor as opaque bytes.
//!
//! Pattern: Value Object - compared by value, no arithmetic. Nothing here verifies a signature or rotates a key.
//!
//! The sealed kernel crate above (the one with `admit`) must use the COMPILED anchor const, never an [`Anchor`] passed in
//! as an argument: an anchor handed in by a caller is no anchor.

use crate::TypeProblem;

/// The length of a [`Fingerprint`] in bytes (a 256-bit key fingerprint or digest).
pub const FINGERPRINT_LEN: usize = 32;

/// Pattern: Value Object - opaque bytes of exactly [`FINGERPRINT_LEN`] (a key fingerprint or a digest). Shown as
/// lower-case hex. No `Default`, no arithmetic, no ordering of meaning.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Fingerprint {
    bytes: Vec<u8>,
}

impl Fingerprint {
    /// The fingerprint of `bytes`, kept as given.
    ///
    /// # Errors
    /// `KernelBadFingerprint`: not exactly [`FINGERPRINT_LEN`] bytes.
    pub fn new(bytes: &[u8]) -> Result<Self, TypeProblem> {
        if bytes.len() == FINGERPRINT_LEN {
            Ok(Self {
                bytes: bytes.to_vec(),
            })
        } else {
            Err(TypeProblem::KernelBadFingerprint)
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
/// offline key that may only co-sign a handover. The second key never signs an entry. No second key means that NO
/// handover is possible and the anchor changes only with a kernel release; it never means "any key". There is no
/// function here that rotates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anchor {
    primary: Fingerprint,
    second_key: Option<Fingerprint>,
}

impl Anchor {
    /// The anchor of `primary` and an optional second offline key.
    ///
    /// # Errors
    /// `KernelBadFingerprint` (`kernel-object.bad-fingerprint`): the second key equals the primary one. Two equal keys
    /// are one key; it must never pass as a second offline key.
    pub fn new(primary: Fingerprint, second_key: Option<Fingerprint>) -> Result<Self, TypeProblem> {
        if second_key.as_ref() == Some(&primary) {
            return Err(TypeProblem::KernelBadFingerprint);
        }
        Ok(Self {
            primary,
            second_key,
        })
    }

    /// The kernel publisher's key fingerprint.
    #[must_use]
    pub fn primary(&self) -> &Fingerprint {
        &self.primary
    }

    /// The second offline key, or none: then rotation is by a kernel release only.
    #[must_use]
    pub fn second_key(&self) -> Option<&Fingerprint> {
        self.second_key.as_ref()
    }

    /// The ONLY signer test for entries: true for exactly the primary fingerprint. The second key never signs an entry.
    #[must_use]
    pub fn is_primary(&self, key: &Fingerprint) -> bool {
        *key == self.primary
    }

    /// True only when both keys are given and they are the primary and the second key (in either order). With no second
    /// key it is never true.
    #[must_use]
    pub fn handover_signers_ok(&self, a: Option<&Fingerprint>, b: Option<&Fingerprint>) -> bool {
        match (a, b, self.second_key.as_ref()) {
            (Some(a), Some(b), Some(second)) => {
                (*a == self.primary && b == second) || (a == second && *b == self.primary)
            }
            _ => false,
        }
    }
}
