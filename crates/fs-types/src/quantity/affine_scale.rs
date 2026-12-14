//! `AffineScale`: a zero with an offset; a point cannot be added to a point.
//!
//! Pattern: Strategy - one of the three scales behind [`Scale`].

use super::{Difference, Exact, QuantityProblem, Scale, ScaleName, UnitFactor};
use crate::{Decimal, UnitRef};

/// Pattern: Strategy - a temperature point: `base = value * factor + offset` (0 Cel is 273.15 K). A point plus a point is
/// refused; a point plus a step (a difference) is the point moved.
#[derive(Clone, Copy, Debug, Default)]
pub struct AffineScale;

impl Scale for AffineScale {
    fn name(&self) -> &ScaleName {
        &ScaleName::Affine
    }

    fn check_unit(&self, _unit: &UnitRef, _factor: &UnitFactor) -> Result<(), QuantityProblem> {
        Ok(())
    }

    fn to_base(&self, value: &Decimal, unit: &UnitFactor) -> Exact {
        Exact::from_decimal(value)
            .times(unit.factor())
            .plus(unit.offset())
    }

    fn from_base(&self, base: &Exact, unit: &UnitFactor) -> Exact {
        base.minus(unit.offset()).times(unit.inverse())
    }

    fn add(
        &self,
        a: &Exact,
        b: &Exact,
        b_is_difference: Difference,
    ) -> Result<Exact, QuantityProblem> {
        match b_is_difference {
            Difference::Point => Err(QuantityProblem::PointPlusPoint),
            Difference::Delta => Ok(a.plus(b)),
        }
    }
}
