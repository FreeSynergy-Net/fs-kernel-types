//! The kinds of name that have synonyms.
//!
//! Pattern: Registry - each kind of name names its table ([`Synonymous`]); the registry ([`SynonymKinds`]) lists the kinds a
//! catalog accepts, one line per kind, behind ONE generic adapter. No `match` over kinds anywhere: a new kind of name is one
//! `impl Synonymous` and one registry line.

use crate::{CheckedName, CommandWord, KindName, PartName, TypeProblem};

/// Pattern: Value Object - the name of one table of the catalog (the table name in `data/synonyms.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SynonymTable(&'static str);

impl SynonymTable {
    /// The table called `name`.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        Self(name)
    }

    /// The table name, for the outer edge (file, message).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl std::fmt::Display for SynonymTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Pattern: Registry key - a kind of name that has synonyms: it names its table of the catalog. A short form is written
/// the way the name is, so the word check is the parse of the name itself.
pub trait Synonymous: CheckedName {
    /// The table of the catalog that holds the short forms of this kind of name.
    const TABLE: SynonymTable;
}

impl Synonymous for PartName {
    const TABLE: SynonymTable = SynonymTable::new("field");
}

impl Synonymous for CommandWord {
    const TABLE: SynonymTable = SynonymTable::new("command");
}

impl Synonymous for KindName {
    const TABLE: SynonymTable = SynonymTable::new("kind");
}

/// Pattern: Adapter - what the registry asks of one kind of name, whatever its type.
trait TableKind {
    fn table(&self) -> SynonymTable;
    fn check(&self, text: &str) -> Result<(), TypeProblem>;
}

/// Pattern: Adapter - the ONE adapter from a [`Synonymous`] kind to the registry.
struct Table<N>(std::marker::PhantomData<N>);

impl<N: Synonymous> TableKind for Table<N> {
    fn table(&self) -> SynonymTable {
        N::TABLE
    }

    fn check(&self, text: &str) -> Result<(), TypeProblem> {
        N::parse(text).map(drop)
    }
}

/// Pattern: Registry - the kinds of name a catalog accepts tables for.
#[derive(Default)]
pub struct SynonymKinds {
    kinds: Vec<Box<dyn TableKind>>,
}

impl SynonymKinds {
    /// No kind yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The kinds this crate ships: one line per kind.
    #[must_use]
    pub fn standard() -> Self {
        Self::new()
            .with::<PartName>()
            .with::<CommandWord>()
            .with::<KindName>()
    }

    /// This registry and the kind `N`.
    #[must_use]
    pub fn with<N: Synonymous + 'static>(mut self) -> Self {
        self.kinds
            .push(Box::new(Table::<N>(std::marker::PhantomData)));
        self
    }

    /// Whether `table` is a registered table.
    #[must_use]
    pub fn knows(&self, table: SynonymTable) -> bool {
        self.find(table).is_some()
    }

    /// The registered table called `name`, if any.
    #[must_use]
    pub fn table_named(&self, name: &str) -> Option<SynonymTable> {
        self.kinds
            .iter()
            .map(|k| k.table())
            .find(|t| t.as_str() == name)
    }

    /// Whether `text` has the form of a name of `table`. `None` when the table is not registered.
    pub(super) fn check(&self, table: SynonymTable, text: &str) -> Option<Result<(), TypeProblem>> {
        self.find(table).map(|k| k.check(text))
    }

    fn find(&self, table: SynonymTable) -> Option<&dyn TableKind> {
        self.kinds
            .iter()
            .find(|k| k.table() == table)
            .map(AsRef::as_ref)
    }
}
