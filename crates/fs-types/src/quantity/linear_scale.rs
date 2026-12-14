//! `LinearScale`: zero is a true zero, values add.
//!
//! Pattern: Strategy - one of the three scales behind [`Scale`].

use super::{Difference, Exact, QuantityProblem, Scale, ScaleName, UnitFactor};
use crate::{Decimal, UnitRef};

/// Pattern: Strategy - mass, length and the like: `base = value * factor`, no offset, a sum is a sum.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinearScale;

impl Scale for LinearScale {
    fn name(&self) -> &ScaleName {
        &ScaleName::Linear
    }

    fn check_unit(&self, unit: &UnitRef, factor: &UnitFactor) -> Result<(), QuantityProblem> {
        if factor.offset().is_zero() {
            Ok(())
        } else {
            Err(QuantityProblem::BadFactor(unit.clone()))
        }
    }

    fn scales_by_ratio(&self) -> bool {
        true
    }

    fn to_base(&self, value: &Decimal, unit: &UnitFactor) -> Exact {
        Exact::from_decimal(value).times(unit.factor())
    }

    fn from_base(&self, base: &Exact, unit: &UnitFactor) -> Exact {
        base.times(unit.inverse())
    }

    fn add(
        &self,
        a: &Exact,
        b: &Exact,
        _b_is_difference: Difference,
    ) -> Result<Exact, QuantityProblem> {
        Ok(a.plus(b))
    }
}
