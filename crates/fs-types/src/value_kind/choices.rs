//! The list of a `choice` part.
//!
//! Pattern: Value Object - the keys that narrow a part of the kind `choice` (an enumeration facet, not a kind of its
//! own). The check itself stays the one of [`Choice`](crate::Choice).

use crate::TypeProblem;
use crate::describe::label_key;

/// Pattern: Value Object - a list of at least one key, in the order written; a key written twice counts once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choices {
    keys: Vec<String>,
}

impl Choices {
    /// The list of a field, as written at the edge.
    ///
    /// # Errors
    /// `Empty`: no key. `Character`: a key is not a lower-case key (`a`, `in-process`).
    pub fn of(written: &[String]) -> Result<Self, TypeProblem> {
        if written.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let mut keys: Vec<String> = Vec::with_capacity(written.len());
        for key in written {
            if !label_key(key) {
                return Err(TypeProblem::Character);
            }
            if !keys.contains(key) {
                keys.push(key.clone());
            }
        }
        Ok(Self { keys })
    }

    /// The keys, for the outer edge only (display, wire).
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(String::as_str)
    }

    pub(super) fn as_slice(&self) -> &[String] {
        &self.keys
    }
}
