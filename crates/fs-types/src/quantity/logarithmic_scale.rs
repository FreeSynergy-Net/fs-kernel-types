//! `LogarithmicScale`: values on a logarithmic scale order, they do not add.
//!
//! Pattern: Strategy - one of the three scales behind [`Scale`].

use super::{Difference, Exact, QuantityProblem, Scale, ScaleName, UnitFactor};
use crate::{Decimal, UnitRef};

/// Pattern: Strategy - UCUM special units such as dB and Np. The exact base value is the value in the logarithmic domain
/// (`value * factor`, so `1 dB` and `0.1 B` meet); the power ratio behind it is irrational and is never computed. Values
/// compare and convert between logarithmic units, but a sum of two is refused ([`QuantityProblem::NotAdditive`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct LogarithmicScale;

impl Scale for LogarithmicScale {
    fn name(&self) -> &ScaleName {
        &ScaleName::Logarithmic
    }

    fn check_unit(&self, unit: &UnitRef, factor: &UnitFactor) -> Result<(), QuantityProblem> {
        if factor.offset().is_zero() {
            Ok(())
        } else {
            Err(QuantityProblem::BadFactor(unit.clone()))
        }
    }

    fn to_base(&self, value: &Decimal, unit: &UnitFactor) -> Exact {
        Exact::from_decimal(value).times(unit.factor())
    }

    fn from_base(&self, base: &Exact, unit: &UnitFactor) -> Exact {
        base.times(unit.inverse())
    }

    fn add(
        &self,
        _a: &Exact,
        _b: &Exact,
        _b_is_difference: Difference,
    ) -> Result<Exact, QuantityProblem> {
        Err(QuantityProblem::NotAdditive)
    }
}
