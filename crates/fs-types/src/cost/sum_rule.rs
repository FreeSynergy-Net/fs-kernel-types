//! `SumRule`: how the costs of one kind add up.
//!
//! Pattern: Strategy - one object per rule behind this trait; a cost kind names its rule as data ([`SumRuleName`](super::SumRuleName)).
//! The planning code tells the rule "add these two" and gets the sum or the reason it cannot; it never inspects units itself.

use super::CostProblem;
use crate::Quantity;

/// Pattern: Strategy - the way two quantities of one cost kind add. Exact, in the unit of the first.
pub trait SumRule: Send + Sync {
    /// `left + right`, in the unit of `left`.
    ///
    /// # Errors
    /// [`CostProblem::Quantity`] (another dimension, no rate between currencies), [`CostProblem::UnitsDiffer`].
    fn sum(&self, left: &Quantity, right: &Quantity) -> Result<Quantity, CostProblem>;
}
