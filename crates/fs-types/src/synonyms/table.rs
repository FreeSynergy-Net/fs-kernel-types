//! The catalog of synonyms.
//!
//! Pattern: Registry - short form to full name, one table per kind of name.

use std::collections::BTreeMap;

use super::{SynonymProblem, SynonymScope, SynonymWord, Synonymous};
use crate::TypeProblem;

const DATA: &str = include_str!("../../data/synonyms.toml");

/// Pattern: Registry - the short forms that mean exactly the same as a full name, per kind of name. Built once (it
/// fails closed), then handed to readers as `&Synonyms`; it has no way to change afterwards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Synonyms {
    tables: BTreeMap<SynonymScope, BTreeMap<String, String>>,
}

impl Synonyms {
    /// The catalog this crate ships (`data/synonyms.toml`). Call it once at the composition root.
    ///
    /// # Errors
    /// [`SynonymProblem`] when the shipped data is refused (a test of this crate proves it is not).
    pub fn standard() -> Result<Self, SynonymProblem> {
        Self::from_toml(DATA)
    }

    /// The catalog of a TOML text: one table per kind of name, `short = "full-name"` lines.
    ///
    /// # Errors
    /// [`SynonymProblem`]: unreadable data (a short form written twice in one table is a TOML error too), an unknown
    /// table, or any refusal of [`Synonyms::from_entries`].
    pub fn from_toml(text: &str) -> Result<Self, SynonymProblem> {
        let root: toml::Table = text.parse().map_err(|_| SynonymProblem::Unreadable)?;
        let mut entries = Vec::new();
        for (table, body) in &root {
            let scope = SynonymScope::from_table(table)
                .ok_or_else(|| SynonymProblem::UnknownScope(SynonymWord::new(table)))?;
            let lines = body.as_table().ok_or(SynonymProblem::Unreadable)?;
            for (short, full) in lines {
                let full = full.as_str().ok_or(SynonymProblem::Unreadable)?;
                entries.push((scope, short.as_str(), full));
            }
        }
        Self::from_entries(entries)
    }

    /// The catalog of `(table, short form, full name)` entries.
    ///
    /// # Errors
    /// [`SynonymProblem`]: a word that is no name of its kind; a short form equal to its name; a short form with two
    /// different names in one table; a short form that is the full name of another entry.
    pub fn from_entries<'a>(
        entries: impl IntoIterator<Item = (SynonymScope, &'a str, &'a str)>,
    ) -> Result<Self, SynonymProblem> {
        let mut tables: BTreeMap<SynonymScope, BTreeMap<String, String>> = BTreeMap::new();
        for (scope, short, full) in entries {
            for word in [short, full] {
                scope.check(word).map_err(|problem| SynonymProblem::Name {
                    scope,
                    word: SynonymWord::new(word),
                    problem,
                })?;
            }
            let word = || SynonymWord::new(short);
            if short == full {
                return Err(SynonymProblem::SameName {
                    scope,
                    word: word(),
                });
            }
            let table = tables.entry(scope).or_default();
            match table.get(short) {
                Some(known) if known != full => {
                    return Err(SynonymProblem::TwoNames {
                        scope,
                        word: word(),
                    });
                }
                _ => {
                    table.insert(short.to_owned(), full.to_owned());
                }
            }
        }
        for (scope, table) in &tables {
            if let Some(short) = table.keys().find(|k| table.values().any(|full| full == *k)) {
                return Err(SynonymProblem::IsFullName {
                    scope: *scope,
                    word: SynonymWord::new(short),
                });
            }
        }
        Ok(Self { tables })
    }

    /// The full name that the short form `text` stands for, in the table of `N`; `None` when `text` is no short form
    /// (a full name or any other text).
    #[must_use]
    pub fn canonical<N: Synonymous>(&self, text: &str) -> Option<N> {
        let full = self.tables.get(&N::SCOPE)?.get(text)?;
        N::parse(full).ok()
    }

    /// The name `text` as it is stored and shown: the full name for a short form, else `text` read as the name itself.
    /// This is the one call a reader makes at the edge.
    ///
    /// # Errors
    /// [`TypeProblem`] of `N` when `text` is neither a short form nor a name.
    pub fn normalise<N: Synonymous>(&self, text: &str) -> Result<N, TypeProblem> {
        match self.canonical::<N>(text) {
            Some(full) => Ok(full),
            None => N::parse(text),
        }
    }

    /// Every `(short form, full name)` of the table of `N`, in the order of the short forms (for the conformance check
    /// and for a help page).
    pub fn entries<N: Synonymous>(&self) -> impl Iterator<Item = (&str, &str)> {
        self.tables
            .get(&N::SCOPE)
            .into_iter()
            .flatten()
            .map(|(short, full)| (short.as_str(), full.as_str()))
    }
}
