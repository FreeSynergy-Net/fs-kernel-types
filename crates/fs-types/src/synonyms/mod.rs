//! `synonyms`: short forms that mean exactly the same as a full name, as data (`data/synonyms.toml`).
//!
//! Pattern: Registry - one catalog of synonyms per kind of name, read once from data and handed to every reader as an
//! object (`&Synonyms`); a reader never keeps a synonym of its own and no field carries a serde alias. The real name is
//! always the full word; a synonym is normalised to it at the edge, once, so what is stored and shown is the full name.
//! The catalog refuses ambiguity (a short form meaning two names) when it is built, never when it is read.

mod catalog;
mod kinds;
mod problem;

pub use catalog::Synonyms;
pub use kinds::{SynonymKinds, SynonymTable, Synonymous};
pub use problem::{SynonymProblem, SynonymWord};
