//! `CostKinds`: every cost kind by its name.
//!
//! Pattern: Registry - cost kinds by name, loaded from data; the same shape as [`Dimensions`](crate::Dimensions) (a name it
//! does not know answers `None`, a name taken is refused and replaces nothing). A host adds or replaces kinds from its catalog
//! by building a new registry from entries. Card: becomes the second kind of the generic `Entries<N, E>` base (post-tag item 17).

use std::collections::BTreeMap;

use super::{Cost, CostKind, CostKindName, CostKindRow, CostProblem, RoleRef};
use crate::{Dimensions, Measure};

/// Pattern: Registry - cost kinds by name (data). A name it does not know answers `None`, never a crash.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CostKinds {
    all: BTreeMap<CostKindName, CostKind>,
}

impl CostKinds {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a kind.
    ///
    /// # Errors
    /// [`CostProblem::DuplicateKind`] when the name is taken (nothing is replaced).
    pub fn insert(&mut self, kind: CostKind) -> Result<(), CostProblem> {
        if self.all.contains_key(kind.name()) {
            return Err(CostProblem::DuplicateKind(kind.name().clone()));
        }
        self.all.insert(kind.name().clone(), kind);
        Ok(())
    }

    /// The kind called `name`.
    #[must_use]
    pub fn get(&self, name: &CostKindName) -> Option<&CostKind> {
        self.all.get(name)
    }

    /// Every kind, in name order.
    pub fn iter(&self) -> impl Iterator<Item = &CostKind> {
        self.all.values()
    }

    /// Tell the kind called `name` to admit `measure` (Tell, don't ask: the caller never fetches the kind to decide for it).
    ///
    /// # Errors
    /// [`CostProblem::UnknownKind`], and the problems of [`CostKind::admit`].
    pub fn admit(
        &self,
        name: &CostKindName,
        measure: Measure,
        role: Option<RoleRef>,
    ) -> Result<Cost, CostProblem> {
        self.get(name)
            .ok_or_else(|| CostProblem::UnknownKind(name.clone()))?
            .admit(measure, role)
    }

    /// The registry the rows describe, parsed against `dimensions` (the shipped rows and a host's catalog rows alike).
    ///
    /// # Errors
    /// The problems of [`CostKindRow::parse`], [`CostProblem::DuplicateKind`], and [`CostProblem::UnknownDerivation`] when a
    /// kind may derive from a kind that is not among the rows (checked after all rows are in, so the order is free).
    pub fn from_rows(
        rows: &[CostKindRow<'_>],
        dimensions: &Dimensions,
    ) -> Result<Self, CostProblem> {
        let mut all = Self::new();
        for row in rows {
            all.insert(row.parse(dimensions)?)?;
        }
        for kind in all.iter() {
            if let Some(from) = kind
                .may_derive_from()
                .iter()
                .find(|from| all.get(from).is_none())
            {
                return Err(CostProblem::UnknownDerivation {
                    kind: kind.name().clone(),
                    from: from.clone(),
                });
            }
        }
        Ok(all)
    }
}
