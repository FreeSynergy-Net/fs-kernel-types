//! The facets this crate ships, and the one place that asks them.
//!
//! Pattern: Registry + Singleton – the data (`data/facets.toml`) read once; a kind asks for the union of the facets it extends.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::read::read;
use super::resolve::resolve;
use super::{FacetProblem, FacetSheet, ResolvedFacets};
use crate::KindName;

const DATA: &str = include_str!("../../../data/facets.toml");

/// The facet entries by name.
#[derive(Clone, Debug)]
pub struct Facets {
    by_name: BTreeMap<KindName, FacetSheet>,
}

impl Facets {
    /// The facets of `data` (the format of `data/facets.toml`).
    ///
    /// # Errors
    /// [`FacetProblem`]: unreadable, a bad or doubled name, an unknown parent.
    pub fn read(data: &str) -> Result<Self, FacetProblem> {
        let by_name = read(data)?
            .into_iter()
            .map(|s| (s.kind.clone(), s))
            .collect();
        Ok(Self { by_name })
    }

    /// The facets this crate ships.
    ///
    /// # Panics
    /// Never in a built crate: the data is checked by a test of this crate.
    #[must_use]
    pub fn shipped() -> &'static Self {
        static SHIPPED: OnceLock<Facets> = OnceLock::new();
        SHIPPED.get_or_init(|| Self::read(DATA).expect("the shipped facets read (tested)"))
    }

    /// The entry named `kind`, if any.
    #[must_use]
    pub fn get(&self, kind: &KindName) -> Option<&FacetSheet> {
        self.by_name.get(kind)
    }

    /// What a kind that extends `extends` gets from the facets: the union of their sets and restrictions.
    ///
    /// # Errors
    /// [`FacetProblem::Forbidden`] (both paths named) or [`FacetProblem::Cycle`].
    pub fn resolve(&self, extends: &[KindName]) -> Result<ResolvedFacets, FacetProblem> {
        resolve(&self.by_name, extends)
    }
}
