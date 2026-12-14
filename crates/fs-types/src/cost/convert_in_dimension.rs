//! `ConvertInDimension`: units of one dimension convert exactly before they add.
//!
//! Pattern: Strategy (object of [`SumRule`]) - delegates to the exact sum of [`Quantity`]; `1 h + 30 min = 1.5 h`.

use super::{CostProblem, SumRule};
use crate::Quantity;

/// Pattern: Strategy - the sum over the exact base of the dimension (time, energy, mass).
#[derive(Clone, Copy, Debug, Default)]
pub struct ConvertInDimension;

impl SumRule for ConvertInDimension {
    fn sum(&self, left: &Quantity, right: &Quantity) -> Result<Quantity, CostProblem> {
        Ok(left.sum(right)?)
    }
}
