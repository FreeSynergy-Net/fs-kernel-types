//! The key of a command.
//!
//! Pattern: Value Object - the contract key of a command, checked once, and the ONE place that joins a kind and a word
//! into it. There is no way to take a key apart into kind and word: both may hold dots (`note.document` + `create` and
//! `note` + `document.create` are the same text), so only somebody who knows the kind can ask for the word
//! ([`CommandKey::word_for`]).

use super::{CheckedName, CommandWord, KindKey};
use crate::TypeProblem;

/// The longest key of a command, in bytes.
pub const COMMAND_KEY_MAX: usize = 128;

/// Pattern: Value Object - the key of a command (`person.update`, `planning.column.create`): at most [`COMMAND_KEY_MAX`]
/// bytes; two or more parts joined by `.`, no part empty; lower-case ASCII letters, digits, `-`, `_`; the first byte a
/// letter. No wildcard can be written. No `Default`: there is no empty command.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommandKey {
    key: String,
}

impl CommandKey {
    /// The key of the command `word` of the kind `kind`: `<kind>.<word>`.
    ///
    /// # Errors
    /// `TooLong` when both together are longer than [`COMMAND_KEY_MAX`]; `Character` when `kind` ends in a dot.
    pub fn joined(kind: &KindKey, word: &CommandWord) -> Result<Self, TypeProblem> {
        Self::of(kind, word.as_str())
    }

    /// The word of this key for the kind `kind`; `None` when the key does not start with `<kind>.`.
    #[must_use]
    pub fn word_for(&self, kind: &KindKey) -> Option<CommandWord> {
        CommandWord::parse(self.word_of(kind)?).ok()
    }

    /// The key of the function `word` (`create`, `member.add`) of the kind `kind`: `<kind>.<word>`.
    ///
    /// # Errors
    /// What [`CheckedName::parse`] refuses in the joined text (a bad `word`, or too long together).
    ///
    /// The older form with bare text; new code uses [`CommandKey::joined`].
    pub fn of(kind: &KindKey, word: &str) -> Result<Self, TypeProblem> {
        Self::parse(&format!("{kind}.{word}"))
    }

    /// The word of this key for the kind `kind`; `None` when the key does not start with `<kind>.`.
    ///
    /// The older form with bare text; new code uses [`CommandKey::word_for`].
    #[must_use]
    pub fn word_of(&self, kind: &KindKey) -> Option<&str> {
        self.key.strip_prefix(kind.as_str())?.strip_prefix('.')
    }
}

impl CheckedName for CommandKey {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > COMMAND_KEY_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_');
        let part = |p: &str| !p.is_empty() && p.bytes().all(inside);
        if !first.is_ascii_lowercase() || !text.contains('.') || !text.split('.').all(part) {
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

/// A set or map of keys is asked with the text a caller sent, without making an object of it first: an unknown or
/// malformed text is simply not found. Equality, order and hash are those of the text.
impl std::borrow::Borrow<str> for CommandKey {
    fn borrow(&self) -> &str {
        &self.key
    }
}

impl std::fmt::Display for CommandKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.key)
    }
}
