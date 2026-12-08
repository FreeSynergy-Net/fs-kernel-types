//! The key of a kind in command keys.
//!
//! Pattern: Value Object - the key of a kind, checked once. It is the first part of the command keys of that kind (`task` of
//! `task.create`, `kinds[].kind` in `commands.json`) and the shape a format fills. It is NOT the [`KindName`](super::KindName)
//! (`Task`, the name of the type description): a link routes by that one.

use super::CheckedName;
use crate::TypeProblem;

/// The longest key of a kind, in bytes.
pub const KIND_KEY_MAX: usize = 64;

/// Pattern: Value Object - the key of a kind (`task`, `note.document`): 1 to [`KIND_KEY_MAX`] bytes of lower-case ASCII
/// letters, digits, `.`, `-`, `_`, the first a letter. No `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindKey {
    key: String,
}

impl CheckedName for KindKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let _ = text;
        todo!("0.7.0 #1 package 2: bodies after the interface review")
    }

    fn as_str(&self) -> &str {
        &self.key
    }
}

impl std::fmt::Display for KindKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.key)
    }
}
