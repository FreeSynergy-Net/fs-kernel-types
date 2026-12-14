//! `Resolved`: the values of an instance, with no trace of where each came from.
//!
//! Pattern: Value Object – resolved values only, no provenance.

use crate::PartName;
use std::collections::BTreeMap;

/// The values an instance shows. It carries no state per field, no mark "inherited" and no template: a reader that
/// knew which fields two instances share would learn that a template exists. It is also what a template hands to its
/// child as the one level of resolution.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Resolved<V> {
    values: BTreeMap<PartName, V>,
}

impl<V> Resolved<V> {
    /// These values and nothing else (the store builds the resolved values of a root template this way).
    #[must_use]
    pub fn new(values: BTreeMap<PartName, V>) -> Self {
        Self { values }
    }

    /// No value at all.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            values: BTreeMap::new(),
        }
    }

    /// The value of a field, or nothing when the field is Empty or unknown.
    #[must_use]
    pub fn value(&self, field: &PartName) -> Option<&V> {
        self.values.get(field)
    }

    /// All the values, by field name.
    pub fn values(&self) -> impl Iterator<Item = (&PartName, &V)> {
        self.values.iter()
    }
}
