//! `Places`: how many decimal places a converted or summed value is stored with.
//!
//! Pattern: Specification - one rule, in one place: the value must not lose what it had. (a) The fewest places, not
//! fewer than the operands had, at which the exact result is a terminating decimal (`500 g` in kg is `0.5`, `1 kg + 400 g`
//! is `1.4`). (b) None exists (`500 g` in pounds): keep the significant digits of the entered value, never fewer places
//! than it had. The dimension's `Rounding` then cuts. If a dimension ever needs another rule it becomes data of the
//! dimension (card C5 of the review).

use super::Exact;
use crate::{Decimal, MathProblem, Rounding};

/// Cut `exact` to a [`Decimal`] that keeps what the `entered` value had; `min` is the larger scale of the operands.
///
/// # Errors
/// [`MathProblem::Overflow`] when the result does not fit a [`Decimal`].
pub(super) fn keep(
    exact: &Exact,
    entered: &Decimal,
    min: u8,
    mode: Rounding,
) -> Result<Decimal, MathProblem> {
    let places = exact
        .places_exact(min, Decimal::MAX_SCALE)
        .unwrap_or_else(|| significant(exact, entered, min));
    exact.to_decimal(places, mode)
}

/// Places that keep the significant digits of `entered` (at least `min`, at most the largest scale).
fn significant(exact: &Exact, entered: &Decimal, min: u8) -> u8 {
    let digits = i32::try_from(entered.mantissa().unsigned_abs().to_string().len()).unwrap_or(0);
    let wanted = digits - exact.magnitude();
    let clamped = wanted.clamp(i32::from(min), i32::from(Decimal::MAX_SCALE));
    u8::try_from(clamped).unwrap_or(Decimal::MAX_SCALE)
}
