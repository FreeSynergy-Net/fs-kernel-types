//! `Dimensions`: every dimension by its name.
//!
//! Pattern: Registry - dimensions by name, loaded from data; the same shape as `ValueKinds` (a name it does not know
//! answers `None`). It is NOT the `extends` resolver: dimensions have no parents, units derive by the UCUM grammar.

use std::collections::BTreeMap;

use super::{Dimension, QuantityProblem};
use crate::DimensionName;

/// Pattern: Registry - dimensions by name (data). A name it does not know answers `None`, never a crash.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dimensions {
    all: BTreeMap<DimensionName, Dimension>,
}

impl Dimensions {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a dimension.
    ///
    /// # Errors
    /// [`QuantityProblem::DuplicateDimension`] when the name is taken (nothing is replaced).
    pub fn insert(&mut self, dimension: Dimension) -> Result<(), QuantityProblem> {
        if self.all.contains_key(dimension.name()) {
            return Err(QuantityProblem::DuplicateDimension(
                dimension.name().clone(),
            ));
        }
        self.all.insert(dimension.name().clone(), dimension);
        Ok(())
    }

    /// The dimension called `name`.
    #[must_use]
    pub fn get(&self, name: &DimensionName) -> Option<&Dimension> {
        self.all.get(name)
    }

    /// Every dimension, in name order.
    pub fn iter(&self) -> impl Iterator<Item = &Dimension> {
        self.all.values()
    }
}
