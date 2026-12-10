//! The key of a kind in command keys.
//!
//! Pattern: Value Object - the key of a kind, checked once. It is the first part of the command keys of that kind (`task` of
//! `task.create`, `kinds[].kind` in `commands.json`) and the shape a format fills. It is NOT the [`KindName`](super::KindName)
//! (`Task`, the name of the type description): a link routes by that one.

use super::CheckedName;
use super::key_parts::all_parts_plain;
use crate::TypeProblem;

/// The longest key of a kind, in bytes.
pub const KIND_KEY_MAX: usize = 64;

/// Pattern: Value Object - the key of a kind (`task`, `note.document`): 1 to [`KIND_KEY_MAX`] bytes of lower-case ASCII
/// letters, digits, `-`, `_`, joined by `.`, no part empty (`note.` and `note..doc` are refused), the first a letter. No `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindKey {
    key: String,
}

impl CheckedName for KindKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > KIND_KEY_MAX {
            return Err(TypeProblem::TooLong);
        }
        if !first.is_ascii_lowercase() || !all_parts_plain(text) {
            return Err(TypeProblem::Character);
        }
        Ok(Self {
            key: text.to_owned(),
        })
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
