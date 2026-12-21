//! The catalog of synonyms.
//!
//! Pattern: Registry - short form to full name, one table per kind of name.
//!
//! Scope of case: ONLY names are matched without regard to case (Unicode full case folding, locale-free: `ß` folds to
//! `ss`, `İ` to `i` + combining dot, `ı` stays `ı`; never locale lower-casing). VALUES are never passed through here and
//! stay case-sensitive; so does anything a foreign standard dictates. The result is always the canonical spelling.
//! Names that have no entry in the catalog are read strictly by their own `parse` (no case change): the catalog
//! knows the canonical spelling only of the names it lists.

use std::collections::BTreeMap;

use super::{SynonymKinds, SynonymProblem, SynonymTable, SynonymWord, Synonymous};
use crate::TypeProblem;

const DATA: &str = include_str!("../../data/synonyms.toml");

/// The case-folded form of a NAME (Unicode full case folding).
fn fold(text: &str) -> String {
    caseless::default_case_fold_str(text)
}

/// One table: short forms and canonical names, each also by its folded form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Table {
    /// short form as written -> full name
    entries: BTreeMap<String, String>,
    /// folded short form -> full name
    by_fold: BTreeMap<String, String>,
    /// folded full name -> full name (its canonical spelling)
    names: BTreeMap<String, String>,
}

/// Pattern: Registry - the short forms that mean exactly the same as a full name, per kind of name. Built once (it
/// fails closed), then handed to readers as `&Synonyms`; it has no way to change afterwards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Synonyms {
    tables: BTreeMap<SynonymTable, Table>,
}

impl Synonyms {
    /// The catalog this crate ships (`data/synonyms.toml`). Call it once at the composition root.
    ///
    /// # Errors
    /// [`SynonymProblem`] when the shipped data is refused (a test of this crate proves it is not).
    pub fn standard() -> Result<Self, SynonymProblem> {
        Self::from_toml(&SynonymKinds::standard(), DATA)
    }

    /// The catalog of a TOML text: one table per registered kind of name, `short = "full-name"` lines.
    ///
    /// # Errors
    /// [`SynonymProblem`]: unreadable data (a short form written twice in one table is a TOML error too), an unknown
    /// table, or any refusal of [`Synonyms::from_entries`].
    pub fn from_toml(kinds: &SynonymKinds, text: &str) -> Result<Self, SynonymProblem> {
        let root: toml::Table = text.parse().map_err(|_| SynonymProblem::Unreadable)?;
        let mut entries = Vec::new();
        for (table, body) in &root {
            let scope = kinds
                .table_named(table)
                .ok_or_else(|| SynonymProblem::UnknownTable(SynonymWord::new(table)))?;
            let lines = body.as_table().ok_or(SynonymProblem::Unreadable)?;
            for (short, full) in lines {
                let full = full.as_str().ok_or(SynonymProblem::Unreadable)?;
                entries.push((scope, short.as_str(), full));
            }
        }
        Self::from_entries(kinds, entries)
    }

    /// The catalog of `(table, short form, full name)` entries.
    ///
    /// # Errors
    /// [`SynonymProblem`]: a word that is no name of its kind; a short form equal to its name (also by case); a short
    /// form with two different names in one table; two short forms or two names that differ only by case; a short form
    /// that is (by case folding) the full name of an entry.
    pub fn from_entries<'a>(
        kinds: &SynonymKinds,
        entries: impl IntoIterator<Item = (SynonymTable, &'a str, &'a str)>,
    ) -> Result<Self, SynonymProblem> {
        let mut tables: BTreeMap<SynonymTable, Table> = BTreeMap::new();
        for (scope, short, full) in entries {
            for word in [short, full] {
                kinds
                    .check(scope, word)
                    .ok_or_else(|| SynonymProblem::UnknownTable(SynonymWord::new(scope.as_str())))?
                    .map_err(|problem| SynonymProblem::Name {
                        table: scope,
                        word: SynonymWord::new(word),
                        problem,
                    })?;
            }
            let word = || SynonymWord::new(short);
            let (fold_short, fold_full) = (fold(short), fold(full));
            if fold_short == fold_full {
                return Err(SynonymProblem::SameName {
                    table: scope,
                    word: word(),
                });
            }
            let table = tables.entry(scope).or_default();
            if let Some(known) = table.entries.get(short) {
                if known == full {
                    continue;
                }
                return Err(SynonymProblem::TwoNames {
                    table: scope,
                    word: word(),
                });
            }
            if table.by_fold.contains_key(&fold_short) {
                return Err(SynonymProblem::CaseOnly {
                    table: scope,
                    word: word(),
                });
            }
            if table.names.get(&fold_full).is_some_and(|n| n != full) {
                return Err(SynonymProblem::CaseOnly {
                    table: scope,
                    word: SynonymWord::new(full),
                });
            }
            table.entries.insert(short.to_owned(), full.to_owned());
            table.by_fold.insert(fold_short, full.to_owned());
            table.names.insert(fold_full, full.to_owned());
        }
        for (scope, table) in &tables {
            if let Some(short) = table
                .entries
                .keys()
                .find(|k| table.names.contains_key(&fold(k)))
            {
                return Err(SynonymProblem::IsFullName {
                    table: *scope,
                    word: SynonymWord::new(short),
                });
            }
        }
        Ok(Self { tables })
    }

    /// The full name that the short form `text` stands for, in the table of `N`, matched without regard to case; `None`
    /// when `text` is no short form (a full name or any other text).
    #[must_use]
    pub fn canonical<N: Synonymous>(&self, text: &str) -> Option<N> {
        let full = self.tables.get(&N::TABLE)?.by_fold.get(&fold(text))?;
        N::parse(full).ok()
    }

    /// The name `text` as it is stored and shown: the canonical spelling for a short form or for a listed full name
    /// written in other case; any other text is read as the name itself (strictly, as typed). Names only: never call it
    /// for a value. This is the one call a reader makes at the edge.
    ///
    /// # Errors
    /// [`TypeProblem`] of `N` when `text` is neither a listed name nor a name.
    pub fn normalise<N: Synonymous>(&self, text: &str) -> Result<N, TypeProblem> {
        if let Some(full) = self.canonical::<N>(text) {
            return Ok(full);
        }
        let listed = self
            .tables
            .get(&N::TABLE)
            .and_then(|t| t.names.get(&fold(text)));
        N::parse(listed.map_or(text, String::as_str))
    }

    /// Every `(short form, full name)` of the table of `N`, in the order of the short forms (for the conformance check
    /// and for a help page).
    pub fn entries<N: Synonymous>(&self) -> impl Iterator<Item = (&str, &str)> {
        self.tables
            .get(&N::TABLE)
            .into_iter()
            .flat_map(|t| t.entries.iter())
            .map(|(short, full)| (short.as_str(), full.as_str()))
    }
}
