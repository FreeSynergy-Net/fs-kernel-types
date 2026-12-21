//! Why a catalog of synonyms is refused.
//!
//! Pattern: Value Object - a typed error; its `Display` is the code of the text object, like the other problems of this crate.

use super::SynonymTable;
use crate::TypeProblem;

/// Pattern: Value Object - a short form as it stood in the data, kept for the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SynonymWord {
    word: String,
}

impl SynonymWord {
    pub(super) fn new(word: &str) -> Self {
        Self {
            word: word.to_owned(),
        }
    }

    /// The word, for the outer edge (message).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.word
    }
}

impl std::fmt::Display for SynonymWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.word)
    }
}

/// Pattern: Value Object - why the catalog is refused (it fails closed: no catalog at all, not a half one).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SynonymProblem {
    /// The data is not readable TOML of the shape `[table]` with `short = "full"` lines.
    Unreadable,
    /// A table this crate has no kind of name for.
    UnknownTable(SynonymWord),
    /// A short form or a full name does not have the form of a name of its kind.
    Name {
        /// The table.
        table: SynonymTable,
        /// The word that was refused.
        word: SynonymWord,
        /// Why.
        problem: TypeProblem,
    },
    /// A short form that is the same as the name it stands for.
    SameName {
        /// The table.
        table: SynonymTable,
        /// The word.
        word: SynonymWord,
    },
    /// A short form that means two different names in one table.
    TwoNames {
        /// The table.
        table: SynonymTable,
        /// The short form.
        word: SynonymWord,
    },
    /// Two short forms, or two full names, that differ only by case.
    CaseOnly {
        /// The table.
        table: SynonymTable,
        /// The word.
        word: SynonymWord,
    },
    /// A short form that is itself the full name of another entry of the table.
    IsFullName {
        /// The table.
        table: SynonymTable,
        /// The short form.
        word: SynonymWord,
    },
}

impl std::fmt::Display for SynonymProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            Self::Unreadable => "unreadable",
            Self::UnknownTable(_) => "unknown-table",
            Self::Name { .. } => "name",
            Self::SameName { .. } => "same-name",
            Self::TwoNames { .. } => "two-names",
            Self::CaseOnly { .. } => "case-only",
            Self::IsFullName { .. } => "is-full-name",
        };
        write!(f, "synonyms.{code}")
    }
}

impl std::error::Error for SynonymProblem {}
