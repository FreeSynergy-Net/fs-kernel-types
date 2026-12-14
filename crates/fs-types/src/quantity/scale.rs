//! `Scale`: how the values of one kind of scale reach the base unit, and whether they add.
//!
//! Pattern: Strategy over a closed set of three scales; dimensions are a Registry from data.

use super::{Difference, Exact, QuantityProblem, ScaleName, UnitFactor};
use crate::{Decimal, UnitRef};

/// Pattern: Strategy over a closed set of three scales (linear, affine, logarithmic); dimensions are a Registry from data.
/// A dimension names its scale; outside code tells the scale what is wanted and gets the exact answer or the reason why not.
pub trait Scale: Send + Sync {
    /// The name of this scale, as a dimension entry writes it.
    fn name(&self) -> &ScaleName;

    /// Whether `unit` may have the factor and offset it has on this scale; refused with [`QuantityProblem::BadFactor`].
    ///
    /// # Errors
    /// [`QuantityProblem::BadFactor`] naming the unit.
    fn check_unit(&self, unit: &UnitRef, factor: &UnitFactor) -> Result<(), QuantityProblem>;

    /// The value in the base unit of the dimension, exact, no rounding.
    fn to_base(&self, value: &Decimal, unit: &UnitFactor) -> Exact;

    /// The number in `unit` that stands for `base`, exact (the way back of [`Scale::to_base`]).
    // The names `to_base` and `from_base` are the ones of the trait review; they take `&self` on purpose (the scale object).
    #[allow(clippy::wrong_self_convention)]
    fn from_base(&self, base: &Exact, unit: &UnitFactor) -> Exact;

    /// Whether a quantity on this scale may be multiplied by a pure number and stay a quantity of the same kind: only a scale
    /// with a true zero may (a ratio scale). `1.5 * 180 Cel` is not `270 Cel`. The default is no, so a scale written by someone
    /// else is refused until it says yes; tell the scale, do not ask what it is called (trait review of TP-1, P3).
    fn scales_by_ratio(&self) -> bool {
        false
    }

    /// `a + b`, both in the base unit. `b_is_difference` says whether `b` is a point or a step.
    ///
    /// # Errors
    /// [`QuantityProblem::PointPlusPoint`] on an affine scale, [`QuantityProblem::NotAdditive`] on a logarithmic one.
    fn add(
        &self,
        a: &Exact,
        b: &Exact,
        b_is_difference: Difference,
    ) -> Result<Exact, QuantityProblem>;
}
