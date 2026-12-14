//! `SameUnitOnly`: only equal units add.
//!
//! Pattern: Strategy (object of [`SumRule`]) - money in one currency per row; a second unit is refused, never converted. A
//! conversion is its own derived line through a dated rate object (later), never implicit.

use super::{CostProblem, SumRule};
use crate::Quantity;

/// Pattern: Strategy - refuse any unit that is not the unit of the first, then add exactly.
#[derive(Clone, Copy, Debug, Default)]
pub struct SameUnitOnly;

impl SumRule for SameUnitOnly {
    fn sum(&self, left: &Quantity, right: &Quantity) -> Result<Quantity, CostProblem> {
        let (a, b) = (&left.measure().unit, &right.measure().unit);
        if a != b {
            return Err(CostProblem::UnitsDiffer {
                left: a.clone(),
                right: b.clone(),
            });
        }
        Ok(left.sum(right)?)
    }
}
