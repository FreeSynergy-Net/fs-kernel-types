//! `SecretText`: the basic type `secret`, a value only its owner reads.
//!
//! Pattern: Value Object around [`Secret`] - checked once, kept as typed (no trim, no change of case, no NFC: a passphrase is
//! compared byte for byte), wiped on drop. It is NEVER shown, logged, put in an error, a name or an export: `Debug` prints a
//! placeholder, there is no `Display` and no `Clone`, and the form masks the field. A frontend that shows it is a bug.
//! Deviation from [`BasicValue`]'s habit of trimming: the rule is the same shape, only the normalising is left out.

use crate::types_capnp::BasicType;
use crate::value::bad_char;
use crate::{BasicValue, Secret, TypeProblem};

/// Longest secret, in characters (a long passphrase or a token; the limit is ours and provisional).
pub const SECRET_MAX: usize = 1024;

/// One line, as typed, never shown.
pub struct SecretText(Secret<String>);

impl SecretText {
    /// The text, for the one place that must really use it (hand it to the vault, derive a key). Never log it.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.expose_secret()
    }
}

impl std::fmt::Debug for SecretText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretText(<hidden>)")
    }
}

impl BasicValue for SecretText {
    const KIND: BasicType = BasicType::Secret;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        if typed.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if typed.chars().any(bad_char) {
            return Err(TypeProblem::Character);
        }
        if typed.chars().count() > SECRET_MAX {
            return Err(TypeProblem::TooLong);
        }
        Ok(Self(Secret::new(typed.to_owned())))
    }

    /// The typed text itself: the one way out of the value, for the store that keeps it (a rule answers with it).
    fn canonical(&self) -> String {
        self.expose().to_owned()
    }
}
