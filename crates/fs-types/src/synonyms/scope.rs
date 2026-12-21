//! The kinds of name that have synonyms.
//!
//! Pattern: Registry key - each kind of name says which table of the catalog is its own ([`Synonymous`]); the one `match`
//! over the closed set of tables is in this file.

use crate::{CheckedName, CommandWord, KindName, PartName, TypeProblem};

/// Pattern: Value Object - one table of the catalog: the kind of name its short forms stand for. The word is the
/// table name in `data/synonyms.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum SynonymScope {
    /// The key word of a forms file, a field of a kind ([`PartName`]).
    Field,
    /// The word of a command ([`CommandWord`]).
    Command,
    /// The name of a kind ([`KindName`]).
    Kind,
}

impl SynonymScope {
    /// The table of this word in the data; `None` for a table this crate does not know (refused by the catalog).
    #[must_use]
    pub fn from_table(word: &str) -> Option<Self> {
        match word {
            "field" => Some(Self::Field),
            "command" => Some(Self::Command),
            "kind" => Some(Self::Kind),
            _ => None,
        }
    }

    /// The table name in the data, for the outer edge (file, message).
    #[must_use]
    pub const fn table(self) -> &'static str {
        match self {
            Self::Field => "field",
            Self::Command => "command",
            Self::Kind => "kind",
        }
    }

    /// Whether `text` has the form of a name of this kind: a short form is written the way the name is.
    pub(super) fn check(self, text: &str) -> Result<(), TypeProblem> {
        match self {
            Self::Field => PartName::parse(text).map(drop),
            Self::Command => CommandWord::parse(text).map(drop),
            Self::Kind => KindName::parse(text).map(drop),
        }
    }
}

/// Pattern: Registry key - a kind of name that has synonyms: it names its table of the catalog.
pub trait Synonymous: CheckedName {
    /// The table of the catalog that holds the short forms of this kind of name.
    const SCOPE: SynonymScope;
}

impl Synonymous for PartName {
    const SCOPE: SynonymScope = SynonymScope::Field;
}

impl Synonymous for CommandWord {
    const SCOPE: SynonymScope = SynonymScope::Command;
}

impl Synonymous for KindName {
    const SCOPE: SynonymScope = SynonymScope::Kind;
}
