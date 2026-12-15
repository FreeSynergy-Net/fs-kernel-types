//! The shipped cost kinds as data: `cost.time`, `cost.points`, `cost.money`, and the dimensions they need.
//!
//! Pattern: Registry of defaults as DATA - const rows read by [`CostKindRow::parse`] (precedent: the media entries); a host
//! adds or replaces kinds by loading rows of its own from its catalog through the same parse. Nothing here is a branch on a
//! kind. Money: the dimension `currency` is NOT built here; the iso4217 list is the host's (package UN-3), so the row for
//! `cost.money` loads only against a [`Dimensions`] that holds it ([`CostProblem::UnknownDimension`] otherwise).

use super::{CostKindRow, CostKinds, CostProblem, RowField};
use crate::{
    CheckedName, Dimension, DimensionName, Dimensions, Exact, Rounding, ScaleName, UcumCode,
    UnitFactor, UnitRef, UnitTable,
};

/// Fibonacci points: the entered steps of `cost.points`.
const POINT_STEPS: &[&str] = &["1", "2", "3", "5", "8", "13", "21"];

/// The shipped rows. Time units are the EXACT ones (`mo` and `a` are not a fixed number of seconds).
pub const COST_KIND_ENTRIES: [CostKindRow<'static>; 3] = [
    CostKindRow {
        name: "cost.time",
        dimension: "time",
        units: &["ucum:s", "ucum:min", "ucum:h", "ucum:d", "ucum:wk"],
        steps: &[],
        sum_rule: "convert-in-dimension",
        sensitivity: "normal",
        takes_factors: true,
        role_split: false,
        derive_from: &[],
    },
    CostKindRow {
        name: "cost.points",
        dimension: "point-count",
        units: &["ucum:{point}"],
        steps: POINT_STEPS,
        sum_rule: "same-unit-only",
        sensitivity: "normal",
        takes_factors: true,
        role_split: true,
        derive_from: &[],
    },
    CostKindRow {
        name: "cost.money",
        dimension: "currency",
        units: &[],
        steps: &[],
        sum_rule: "same-unit-only",
        sensitivity: "pay",
        takes_factors: true,
        role_split: false,
        derive_from: &["cost.time"],
    },
];

/// Dimensions the unit table knows: `(dimension, UCUM codes)`.
const TABLE_DIMENSIONS: [(&str, &[&str]); 1] = [("time", &["s", "min", "h", "d", "wk"])];

/// Dimensions of our own, each unit its own base of factor 1: `(dimension, UCUM annotation)`. `{point}` is a UCUM annotation
/// the table files under the shared property `number`; points get an own dimension so they never mix with pieces.
const OWN_DIMENSIONS: [(&str, &str); 1] = [("point-count", "{point}")];

fn field<T>(which: RowField, got: Result<T, crate::TypeProblem>) -> Result<T, CostProblem> {
    got.map_err(|problem| CostProblem::Field {
        field: which,
        problem,
    })
}

/// The dimensions the shipped rows need, except money: `time` from the unit table, and the own `point-count`.
///
/// # Errors
/// [`CostProblem::Quantity`] when the table does not know a time unit (it fails loud), [`CostProblem::Field`] for bad data.
pub fn cost_dimensions(table: &dyn UnitTable) -> Result<Vec<Dimension>, CostProblem> {
    let mut all = Vec::new();
    for (dimension, codes) in TABLE_DIMENSIONS {
        let name = field(RowField::Dimension, DimensionName::parse(dimension))?;
        let allowed = codes
            .iter()
            .map(|code| field(RowField::Unit, UcumCode::parse(code)))
            .collect::<Result<Vec<_>, _>>()?;
        all.push(Dimension::from_table(
            name,
            ScaleName::Linear,
            Rounding::HalfEven,
            &allowed,
            table,
        )?);
    }
    for (dimension, code) in OWN_DIMENSIONS {
        let name = field(RowField::Dimension, DimensionName::parse(dimension))?;
        let unit = field(RowField::Unit, UnitRef::ucum(code))?;
        let factor = UnitFactor::new(name.clone(), Exact::one(), Exact::zero())
            .map_err(crate::QuantityProblem::from)?;
        all.push(Dimension::new(
            name,
            ScaleName::Linear,
            Rounding::HalfEven,
            vec![(unit, factor)],
        )?);
    }
    Ok(all)
}

/// The shipped kinds, parsed against `dimensions` (which must hold `time`, `point-count` and the host's `currency`).
///
/// # Errors
/// The problems of [`CostKinds::from_rows`].
pub fn shipped_cost_kinds(dimensions: &Dimensions) -> Result<CostKinds, CostProblem> {
    CostKinds::from_rows(&COST_KIND_ENTRIES, dimensions)
}
