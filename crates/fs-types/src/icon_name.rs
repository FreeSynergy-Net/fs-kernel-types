//! `IconName`: the name of an icon, checked once.
//!
//! Pattern: Value Object (parse, do not validate) - a freedesktop-style icon NAME (`document-save`), never a file or a path; an icon
//! set outside the code looks it up (CLAUDE.md §7a.9). Deviation from [`CheckedName`](crate::contract_name::CheckedName), the nearest
//! base: its error is the shared `TypeProblem`; an icon name answers with its own typed [`IconNameProblem`].

use std::fmt;

/// The longest icon name, in bytes (the stricter of the limits the copies had: 64 and 96).
pub const ICON_NAME_MAX: usize = 64;

/// Why a text is no icon name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IconNameProblem {
    /// Nothing is written.
    Empty,
    /// Longer than [`ICON_NAME_MAX`].
    TooLong,
    /// The name does not start with a lower-case letter.
    BadStart,
    /// A character no icon name has: a capital, a space, a path separator, a dot, anything outside ASCII.
    BadCharacter,
}

impl IconNameProblem {
    /// The stable code, as a translation key suffix (`problem.<code>`).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Empty => "icon-name.empty",
            Self::TooLong => "icon-name.too-long",
            Self::BadStart => "icon-name.bad-start",
            Self::BadCharacter => "icon-name.bad-character",
        }
    }
}

impl fmt::Display for IconNameProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for IconNameProblem {}

/// Pattern: Value Object - an icon name: 1 to [`ICON_NAME_MAX`] bytes of lower-case ASCII letters, digits, `-` and `_`, the first a
/// letter. No `.`, no capital, no `/`, so no path and no `..` can be a name. Kept exactly as written. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IconName {
    name: String,
}

impl IconName {
    /// The icon name in `text`.
    ///
    /// # Errors
    /// [`IconNameProblem`] when `text` is empty, too long, starts with anything but a lower-case letter, or holds another character.
    pub fn parse(text: &str) -> Result<Self, IconNameProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(IconNameProblem::Empty);
        };
        if text.len() > ICON_NAME_MAX {
            return Err(IconNameProblem::TooLong);
        }
        if !first.is_ascii_lowercase() {
            return Err(IconNameProblem::BadStart);
        }
        let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_';
        if !text.bytes().all(inside) {
            return Err(IconNameProblem::BadCharacter);
        }
        Ok(Self {
            name: text.to_owned(),
        })
    }

    /// The name as written: the outer edge (wire, file), where an icon set looks for it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for IconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}
