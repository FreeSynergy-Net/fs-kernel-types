//! `Places`: how many decimal places a converted or summed value is stored with.
//!
//! Pattern: Specification - one rule, in one place: the value must not lose what any operand had. (a) The fewest places, not
//! fewer than the operands had, at which the exact result is a terminating decimal (`500 g` in kg is `0.5`, `1 kg + 400 g`
//! is `1.4`). (b) None exists (`500 g` in pounds, `1 [lb_av] + 1 g`): the largest of the places each operand needs to keep
//! its significant digits, measured in the unit of the result. The dimension's `Rounding` then cuts. If a dimension ever
//! needs another rule it becomes data of the dimension (card C5 of the review).

use super::Exact;
use crate::{Decimal, MathProblem, Rounding};

/// One operand of a conversion or sum: the value as entered and the same value measured in the unit of the result.
pub(super) struct Operand {
    /// The value as entered (its scale and its digits count).
    pub(super) entered: Decimal,
    /// The exact value in the unit of the result.
    pub(super) in_result_unit: Exact,
}

/// Cut `exact` to a [`Decimal`] that keeps what every operand had.
///
/// # Errors
/// [`MathProblem::Overflow`] when the result does not fit a [`Decimal`].
pub(super) fn keep(
    exact: &Exact,
    operands: &[Operand],
    mode: Rounding,
) -> Result<Decimal, MathProblem> {
    let min = operands
        .iter()
        .map(|o| o.entered.scale())
        .max()
        .unwrap_or(0);
    let places = exact
        .places_exact(min, Decimal::MAX_SCALE)
        .unwrap_or_else(|| significant(operands, min));
    exact.to_decimal(places, mode)
}

/// The largest number of places an operand needs for its significant digits (at least `min`, at most the largest scale).
fn significant(operands: &[Operand], min: u8) -> u8 {
    let wanted = operands
        .iter()
        .map(|o| {
            let digits = o.entered.mantissa().unsigned_abs().to_string().len();
            i32::try_from(digits).unwrap_or(0) - o.in_result_unit.magnitude()
        })
        .max()
        .unwrap_or(0);
    let clamped = wanted.clamp(i32::from(min), i32::from(Decimal::MAX_SCALE));
    u8::try_from(clamped).unwrap_or(Decimal::MAX_SCALE)
}
