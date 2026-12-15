//! `KindSheet`: one kind as written in its sheet.
//!
//! Pattern: Builder (value object) – a kind's parents and its OWN part only. Never read by a frontend; only
//! `TypeRegistry::resolve` turns it into a [`TypeDescription`], which is always resolved.

use super::{DescriptionProblem, TypeDescription};
use crate::KindName;
use crate::types_capnp::Lineage;

/// A kind as written: its own fields and commands plus the names of its parents.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct KindSheet {
    kind: KindName,
    own: TypeDescription,
    extends: Vec<KindName>,
}

impl KindSheet {
    /// A sheet with `own` (the kind's own fields and commands) and no parents yet. Checked as a description is checked;
    /// parents `own` may carry are dropped (a sheet's own part has none).
    ///
    /// # Errors
    /// The defect of the own part, or a type name that is no [`KindName`].
    pub fn new(mut own: TypeDescription) -> Result<Self, DescriptionProblem> {
        own.validate()?;
        let kind = own
            .kind_name()
            .map_err(|_| DescriptionProblem::BadName(own.name.clone()))?;
        own.extends.clear();
        own.lineage = Lineage::Many;
        Ok(Self {
            kind,
            own,
            extends: Vec::new(),
        })
    }

    /// Add a parent; the listed order is kept. A parent named twice is refused when the sheet is resolved.
    #[must_use]
    pub fn extends(mut self, parent: KindName) -> Self {
        self.extends.push(parent);
        self
    }

    /// Say whether kinds below this one take one parent only (`Lineage::Single`). Data on the kind; the resolver
    /// enforces it, no name is tested anywhere.
    #[must_use]
    pub fn lineage(mut self, lineage: Lineage) -> Self {
        self.own.lineage = lineage;
        self
    }

    /// The parents, in listed order.
    #[must_use]
    pub fn parents(&self) -> &[KindName] {
        &self.extends
    }

    /// The name of the kind (checked once in [`Self::new`]).
    #[must_use]
    pub fn kind(&self) -> &KindName {
        &self.kind
    }

    /// The own part: the fields and commands this kind adds, nothing inherited.
    #[must_use]
    pub fn own(&self) -> &TypeDescription {
        &self.own
    }
}
