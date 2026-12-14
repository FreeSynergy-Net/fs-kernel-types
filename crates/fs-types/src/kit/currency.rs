//! The `currency` dimension as an entry of data, for the conformance check and the tests.
//!
//! Pattern: Factory over data - builds the entry from the currency codes it is given (the iso4217 list is DATA, not a list in
//! code). Deviation from cut C, D1: `currency` is not a UCUM property; its units are `iso4217:` codes, each its own base
//! (factor 1), and the entry holds NO rate: two different currencies are refused by `Quantity` with `QuantityProblem::NoRate`
//! (only a dated rate object may derive a value, later). Where the shipped entry lives (the catalog and the full iso4217
//! list, package UN-3) is a card; until then the entry is built here from the codes of the caller.

use crate::quantity::CURRENCY_DIMENSION;
use crate::{
    CheckedName, Dimension, DimensionName, Exact, QuantityProblem, Rounding, ScaleName, UnitFactor,
    UnitRef,
};

/// The `currency` dimension with the given ISO 4217 codes (`"EUR"`, `"USD"`), linear, half-even rounding.
///
/// # Errors
/// [`QuantityProblem::BadUnit`] for a code that is no currency code, and the problems of [`Dimension::new`].
pub fn currency_dimension(codes: &[&str]) -> Result<Dimension, QuantityProblem> {
    let name = DimensionName::parse(CURRENCY_DIMENSION)?;
    let (one, zero) = (Exact::ratio(1, 1)?, Exact::ratio(0, 1)?);
    let units = codes
        .iter()
        .map(|code| {
            let unit = UnitRef::parse(&format!("iso4217:{code}"))?;
            let factor = UnitFactor::new(name.clone(), one.clone(), zero.clone())?;
            Ok((unit, factor))
        })
        .collect::<Result<Vec<_>, QuantityProblem>>()?;
    Dimension::new(name, ScaleName::Linear, Rounding::HalfEven, units)
}
