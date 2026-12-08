//! The word of a command.
//!
//! Pattern: Value Object - what a command does with its kind (`create`, `member.add`), checked once. It is the part of a
//! [`CommandKey`](super::CommandKey) after the kind.

use super::{COMMAND_KEY_MAX, CheckedName};
use crate::TypeProblem;

/// The longest word of a command, in bytes: what a key leaves beside the shortest kind and the dot.
pub const COMMAND_WORD_MAX: usize = COMMAND_KEY_MAX - 2;

/// Pattern: Value Object - the word of a command (`create`, `member.add`): 1 to [`COMMAND_WORD_MAX`] bytes; one or more
/// parts joined by `.`, no part empty; lower-case ASCII letters, digits, `-`, `_`. No `Default`: there is no empty word.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommandWord {
    word: String,
}

impl CheckedName for CommandWord {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > COMMAND_WORD_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_');
        let part = |p: &str| !p.is_empty() && p.bytes().all(inside);
        if !text.split('.').all(part) {
            return Err(TypeProblem::Character);
        }
        Ok(Self {
            word: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.word
    }
}

impl std::fmt::Display for CommandWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.word)
    }
}
