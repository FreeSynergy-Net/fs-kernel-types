//! The unit entries the media kits stand on: bytes and pixels.
//!
//! Pattern: Registry data – the two dimension entries (`amount-of-information` with `ucum:By`, `pixel-count` with `ucum:{pixel}`)
//! as DATA the host puts into the rules (`BasicRules::with_dimensions`); the kits only name them
//! ([`SIZE_DIMENSION`], [`PIXEL_DIMENSION`]). A field whose rules hold no such entry is refused (fail closed).

use super::{PIXEL_DIMENSION, SIZE_DIMENSION};
use crate::{
    CheckedName, Dimension, DimensionName, Dimensions, Exact, QuantityProblem, Rounding, ScaleName,
    UcumCode, UnitFactor, UnitRef, UnitTable,
};

/// The dimension entries of the media kits: `amount-of-information` (the unit `By`, its factor from `table`) and `pixel-count`
/// (the annotation unit `{pixel}`, factor 1: UCUM has no property for it, so the entry is ours, one unit only).
///
/// # Errors
/// What `table` says about `By` (it must name the property `amount-of-information`), or a name or factor that does not hold.
pub fn media_dimensions(table: &dyn UnitTable) -> Result<Dimensions, QuantityProblem> {
    let mut all = Dimensions::new();
    all.insert(Dimension::from_table(
        DimensionName::parse(SIZE_DIMENSION)?,
        ScaleName::Linear,
        Rounding::HalfEven,
        &[UcumCode::parse("By")?],
        table,
    )?)?;
    let pixels = DimensionName::parse(PIXEL_DIMENSION)?;
    let one = UnitFactor::new(pixels.clone(), Exact::from_i128(1), Exact::from_i128(0))?;
    all.insert(Dimension::new(
        pixels,
        ScaleName::Linear,
        Rounding::HalfEven,
        vec![(UnitRef::ucum("{pixel}")?, one)],
    )?)?;
    Ok(all)
}
