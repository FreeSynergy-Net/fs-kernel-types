//! `CostKindRow`: the text form of one cost kind entry, and the one way it becomes a [`CostKind`].
//!
//! Pattern: Factory (parse, don't validate) - the edge form of an entry is all text, as a catalog or a const row holds it;
//! [`CostKindRow::parse`] checks every field once and answers a typed refusal naming the field. A typo never falls back to a
//! default (a wrong sum rule or sensitivity class would silently change what a kind means). The same parse serves the shipped
//! rows and the rows a host loads from its catalog, so a new kind is a new row and no code.

use super::{CostKind, CostKindName, CostProblem, SensitivityName, SumRuleName};
use crate::{CheckedName, Decimal, DimensionName, Dimensions, TypeProblem, UnitRef};

/// Which column of a row was wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowField {
    /// The name of the kind.
    Name,
    /// The name of the dimension.
    Dimension,
    /// One of the allowed units.
    Unit,
    /// One value of the scale of entered values.
    Scale,
    /// The sum rule word.
    SumRule,
    /// The sensitivity class.
    Sensitivity,
    /// One of the kinds it may derive from.
    DeriveFrom,
}

/// Pattern: Value Object - one entry as text (all fields are the outer edge: a catalog cell or a const).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostKindRow<'a> {
    /// `cost.time`.
    pub name: &'a str,
    /// The dimension it holds, by name (it must be in the registry the row is parsed against).
    pub dimension: &'a str,
    /// The allowed units in text form (`ucum:h`); EMPTY means every unit the dimension holds.
    pub units: &'a [&'a str],
    /// The scale of entered values; empty means none.
    pub scale: &'a [&'a str],
    /// The sum rule word (`convert-in-dimension`, `same-unit-only`).
    pub sum_rule: &'a str,
    /// The sensitivity class name.
    pub sensitivity: &'a str,
    /// Whether lane and actor factors apply.
    pub takes_factors: bool,
    /// Whether a cost of it may carry a role.
    pub role_split: bool,
    /// The kinds a rate may derive it from.
    pub derive_from: &'a [&'a str],
}

fn field<T>(which: RowField, got: Result<T, TypeProblem>) -> Result<T, CostProblem> {
    got.map_err(|problem| CostProblem::Field {
        field: which,
        problem,
    })
}

impl CostKindRow<'_> {
    /// The kind this row describes, against the dimensions it may hold.
    ///
    /// # Errors
    /// [`CostProblem::Field`] (the column is named), [`CostProblem::UnknownDimension`], and the problems of
    /// [`CostKind::new`] and [`CostKind::with_scale`]. Whether the kinds in `derive_from` exist is checked when the whole
    /// set is loaded ([`CostKinds::from_rows`](super::CostKinds::from_rows)).
    pub fn parse(&self, dimensions: &Dimensions) -> Result<CostKind, CostProblem> {
        let name = field(RowField::Name, CostKindName::parse(self.name))?;
        let dimension_name = field(RowField::Dimension, DimensionName::parse(self.dimension))?;
        let dimension = dimensions
            .get(&dimension_name)
            .ok_or(CostProblem::UnknownDimension(dimension_name))?
            .clone();
        let units = if self.units.is_empty() {
            dimension.units().map(|(unit, _)| unit.clone()).collect()
        } else {
            self.units
                .iter()
                .map(|text| field(RowField::Unit, UnitRef::parse(text)))
                .collect::<Result<Vec<_>, _>>()?
        };
        let sum_rule = field(RowField::SumRule, SumRuleName::parse(self.sum_rule))?;
        let sensitivity = field(
            RowField::Sensitivity,
            SensitivityName::parse(self.sensitivity),
        )?;
        let mut kind = CostKind::new(name, dimension, units, sum_rule, sensitivity)?;
        if !self.scale.is_empty() {
            let values = self
                .scale
                .iter()
                .map(|text| field(RowField::Scale, Decimal::parse(text)))
                .collect::<Result<Vec<_>, _>>()?;
            kind = kind.with_scale(values)?;
        }
        if !self.takes_factors {
            kind = kind.without_factors();
        }
        if self.role_split {
            kind = kind.with_role_split();
        }
        let derive = self
            .derive_from
            .iter()
            .map(|text| field(RowField::DeriveFrom, CostKindName::parse(text)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(kind.deriving_from(derive))
    }
}
