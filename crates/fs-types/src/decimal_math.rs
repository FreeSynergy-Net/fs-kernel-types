//! The arithmetic of `Decimal`: exact, or an error; rounding only when asked for, with the mode named.
//!
//! Pattern: Strategy – [`Rounding`] is the one place where a mode is chosen; addition, subtraction and multiplication
//! have no mode because their result is exact or [`MathProblem::Overflow`] / [`MathProblem::Scale`]. Division and
//! `round` take the places to keep and the mode, never a default.
//!
//! The work is done in `i128` (two 64-bit numbers and their products fit), so no step can wrap around.

use crate::{Decimal, MathProblem};

/// How a number is cut to fewer places. Chosen by the caller every time; there is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rounding {
    /// Towards zero (cut off).
    Down,
    /// Away from zero whenever something is cut off.
    Up,
    /// Towards minus infinity.
    Floor,
    /// Towards plus infinity.
    Ceiling,
    /// To the nearest; exactly half goes away from zero (commercial rounding).
    HalfUp,
    /// To the nearest; exactly half goes to the even neighbour (banker's rounding).
    HalfEven,
}

impl Rounding {
    /// Whether a cut-off remainder pushes the result one step away from zero. `negative`: the exact result is below
    /// zero; `half`: the remainder against half of the divisor; `odd`: the kept whole part is odd. The one place of
    /// the rule, shared by `Decimal` and `Exact`.
    pub(crate) fn goes_away(self, negative: bool, half: std::cmp::Ordering, odd: bool) -> bool {
        match self {
            Self::Down => false,
            Self::Up => true,
            Self::Floor => negative,
            Self::Ceiling => !negative,
            Self::HalfUp => half.is_ge(),
            Self::HalfEven => half.is_gt() || (half.is_eq() && odd),
        }
    }
}

const fn pow10(n: u32) -> Option<i128> {
    10i128.checked_pow(n)
}

/// `value` with `scale`, as an `i128` at the larger scale `to` (`to >= scale`).
fn lift(d: &Decimal, to: u8) -> Result<i128, MathProblem> {
    let f = pow10(u32::from(to - d.scale)).ok_or(MathProblem::Overflow)?;
    i128::from(d.mantissa)
        .checked_mul(f)
        .ok_or(MathProblem::Overflow)
}

fn make(mantissa: i128, scale: u8) -> Result<Decimal, MathProblem> {
    let mantissa = i64::try_from(mantissa).map_err(|_| MathProblem::Overflow)?;
    Decimal::new(mantissa, scale)
}

impl Decimal {
    /// `self + rhs`, exact; the scale is the larger of the two.
    ///
    /// # Errors
    /// [`MathProblem::Overflow`] when the sum does not fit 64 bit.
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, MathProblem> {
        let s = self.scale.max(rhs.scale);
        let sum = lift(self, s)?
            .checked_add(lift(rhs, s)?)
            .ok_or(MathProblem::Overflow)?;
        make(sum, s)
    }

    /// `self - rhs`, exact; the scale is the larger of the two.
    ///
    /// # Errors
    /// [`MathProblem::Overflow`] when the difference does not fit 64 bit.
    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, MathProblem> {
        let s = self.scale.max(rhs.scale);
        let diff = lift(self, s)?
            .checked_sub(lift(rhs, s)?)
            .ok_or(MathProblem::Overflow)?;
        make(diff, s)
    }

    /// `-self`.
    ///
    /// # Errors
    /// [`MathProblem::Overflow`] for `i64::MIN`.
    pub fn checked_neg(&self) -> Result<Self, MathProblem> {
        make(-i128::from(self.mantissa), self.scale)
    }

    /// `self * rhs`, exact; the scale is the sum of the two. Use [`Decimal::round`] afterwards to get fewer places.
    ///
    /// # Errors
    /// [`MathProblem::Scale`] when the sum of the scales is more than [`Decimal::MAX_SCALE`] (nothing is rounded to
    /// make it fit), [`MathProblem::Overflow`] when the product does not fit 64 bit.
    pub fn checked_mul(&self, rhs: &Self) -> Result<Self, MathProblem> {
        let s = self.scale + rhs.scale;
        let p = i128::from(self.mantissa)
            .checked_mul(i128::from(rhs.mantissa))
            .ok_or(MathProblem::Overflow)?;
        if s > Self::MAX_SCALE {
            return Err(MathProblem::Scale);
        }
        make(p, s)
    }

    /// `self / rhs`, cut to `places` decimal places with `mode`.
    ///
    /// # Errors
    /// [`MathProblem::DivideByZero`], [`MathProblem::Scale`] (`places` too large), [`MathProblem::Overflow`].
    pub fn div(&self, rhs: &Self, places: u8, mode: Rounding) -> Result<Self, MathProblem> {
        if rhs.mantissa == 0 {
            return Err(MathProblem::DivideByZero);
        }
        if places > Self::MAX_SCALE {
            return Err(MathProblem::Scale);
        }
        // value = (ma / 10^sa) / (mb / 10^sb); the result is q / 10^places with q = ma * 10^e / mb, e = places + sb - sa
        // (the powers of ten are cut against each other first, so an overflow means the result does not fit).
        let e = i32::from(places) + i32::from(rhs.scale) - i32::from(self.scale);
        let (up, down) = (e.max(0).unsigned_abs(), (-e).max(0).unsigned_abs());
        let num = i128::from(self.mantissa)
            .checked_mul(pow10(up).ok_or(MathProblem::Overflow)?)
            .ok_or(MathProblem::Overflow)?;
        let den = i128::from(rhs.mantissa)
            .checked_mul(pow10(down).ok_or(MathProblem::Overflow)?)
            .ok_or(MathProblem::Overflow)?;
        make(divide(num, den, mode)?, places)
    }

    /// The number cut to `places` decimal places with `mode` (more places than it has: the same number, longer).
    ///
    /// # Errors
    /// [`MathProblem::Scale`] (`places` too large), [`MathProblem::Overflow`].
    pub fn round(&self, places: u8, mode: Rounding) -> Result<Self, MathProblem> {
        if places > Self::MAX_SCALE {
            return Err(MathProblem::Scale);
        }
        if places >= self.scale {
            return make(lift(self, places)?, places);
        }
        let den = pow10(u32::from(self.scale - places)).ok_or(MathProblem::Overflow)?;
        make(divide(i128::from(self.mantissa), den, mode)?, places)
    }
}

/// `num / den` as a whole number, rounded by `mode`. `den` is not zero.
fn divide(num: i128, den: i128, mode: Rounding) -> Result<i128, MathProblem> {
    let (q, r) = (num / den, num % den);
    if r == 0 {
        return Ok(q);
    }
    let sign: i128 = if (num < 0) == (den < 0) { 1 } else { -1 };
    let twice = r
        .unsigned_abs()
        .checked_mul(2)
        .ok_or(MathProblem::Overflow)?;
    let half = twice.cmp(&den.unsigned_abs());
    let away = mode.goes_away(sign < 0, half, q % 2 != 0);
    if away {
        q.checked_add(sign).ok_or(MathProblem::Overflow)
    } else {
        Ok(q)
    }
}
