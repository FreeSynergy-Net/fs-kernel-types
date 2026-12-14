//! `Exact`: an exact rational number for comparing, summing and converting.
//!
//! Pattern: Adapter - our value object over `num_rational::BigRational` (MIT OR Apache-2.0, pure Rust, no float). A unit
//! factor such as `0.45359237` is a rational without loss; the numbers are unbounded, so add, subtract and multiply never
//! overflow. Only dividing by zero and turning back into a [`Decimal`] can fail, and the second one always says how it
//! rounds.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::{Decimal, MathProblem, Rounding};

/// An exact rational number. Equal numbers are equal values (`1/2 == 2/4`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Exact(BigRational);

impl Exact {
    /// Zero.
    #[must_use]
    pub fn zero() -> Self {
        Self(BigRational::zero())
    }

    /// One.
    #[must_use]
    pub fn one() -> Self {
        Self(BigRational::one())
    }

    /// The number a [`Decimal`] stands for, without loss (`1250` with scale 2 is `25/2`).
    #[must_use]
    pub fn from_decimal(value: &Decimal) -> Self {
        let scale = u32::from(value.scale());
        Self(BigRational::new(
            BigInt::from(value.mantissa()),
            BigInt::from(10).pow(scale),
        ))
    }

    /// The whole number `value` (a unit table gives its digits as an integer and a power of ten).
    #[must_use]
    pub(crate) fn from_i128(value: i128) -> Self {
        Self(BigRational::from_integer(BigInt::from(value)))
    }

    /// `numerator / denominator`.
    ///
    /// # Errors
    /// [`MathProblem::DivideByZero`] when `denominator` is zero.
    pub fn ratio(numerator: i64, denominator: i64) -> Result<Self, MathProblem> {
        if denominator == 0 {
            return Err(MathProblem::DivideByZero);
        }
        Ok(Self(BigRational::new(
            BigInt::from(numerator),
            BigInt::from(denominator),
        )))
    }

    /// `self * 10^exponent`, the form a decimal factor with an exponent comes in (`4.5359237` and `-1` is `0.45359237`).
    #[must_use]
    pub fn times_ten_pow(&self, exponent: i32) -> Self {
        let power = Self(BigRational::from_integer(
            BigInt::from(10).pow(exponent.unsigned_abs()),
        ));
        if exponent >= 0 {
            self.times(&power)
        } else {
            Self(&self.0 / &power.0)
        }
    }

    /// Whether the number is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    /// `self + rhs`.
    #[must_use]
    pub fn plus(&self, rhs: &Self) -> Self {
        Self(&self.0 + &rhs.0)
    }

    /// `self - rhs`.
    #[must_use]
    pub fn minus(&self, rhs: &Self) -> Self {
        Self(&self.0 - &rhs.0)
    }

    /// `self * rhs`.
    #[must_use]
    pub fn times(&self, rhs: &Self) -> Self {
        Self(&self.0 * &rhs.0)
    }

    /// `self / rhs`.
    ///
    /// # Errors
    /// [`MathProblem::DivideByZero`].
    pub fn divided_by(&self, rhs: &Self) -> Result<Self, MathProblem> {
        if rhs.is_zero() {
            return Err(MathProblem::DivideByZero);
        }
        Ok(Self(&self.0 / &rhs.0))
    }

    /// The fewest decimal places in `min..=max` at which the number is a terminating decimal that fits a [`Decimal`];
    /// `None` when there is none (`1/3`, or a value too large).
    #[must_use]
    pub(crate) fn places_exact(&self, min: u8, max: u8) -> Option<u8> {
        (min..=max.min(Decimal::MAX_SCALE)).find(|&places| {
            self.to_decimal(places, Rounding::Down)
                .is_ok_and(|cut| Self::from_decimal(&cut) == *self)
        })
    }

    /// The power of ten `m` with `0.1 <= |self| / 10^m < 1` (the digits in front of the point, or minus the zeros
    /// behind it); 0 for zero.
    #[must_use]
    pub(crate) fn magnitude(&self) -> i32 {
        if self.is_zero() {
            return 0;
        }
        let (ten, mut v, mut m) = (BigInt::from(10), self.0.abs(), 0);
        let tenth = BigRational::new(BigInt::one(), ten.clone());
        let ten = BigRational::from_integer(ten);
        while v >= BigRational::one() {
            v /= &ten;
            m += 1;
        }
        while v < tenth {
            v *= &ten;
            m -= 1;
        }
        m
    }

    /// The number cut to `places` decimal places with `mode` (the caller always names the mode).
    ///
    /// # Errors
    /// [`MathProblem::Scale`] (`places` above [`Decimal::MAX_SCALE`]), [`MathProblem::Overflow`] (does not fit a
    /// [`Decimal`]).
    pub fn to_decimal(&self, places: u8, mode: Rounding) -> Result<Decimal, MathProblem> {
        if places > Decimal::MAX_SCALE {
            return Err(MathProblem::Scale);
        }
        let num = self.0.numer() * BigInt::from(10).pow(u32::from(places));
        let den = self.0.denom();
        let (q, r) = (&num / den, &num % den);
        let q = if r.is_zero() {
            q
        } else {
            let half = (r.abs() * BigInt::from(2)).cmp(den);
            let negative = num.is_negative();
            if mode.goes_away(negative, half, (&q % 2) != BigInt::zero()) {
                if negative { q - 1 } else { q + 1 }
            } else {
                q
            }
        };
        let mantissa = q.to_i64().ok_or(MathProblem::Overflow)?;
        Decimal::new(mantissa, places)
    }
}

impl std::fmt::Display for Exact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

impl From<&Decimal> for Exact {
    fn from(value: &Decimal) -> Self {
        Self::from_decimal(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(text: &str) -> Exact {
        Exact::from_decimal(&Decimal::parse(text).unwrap())
    }

    #[test]
    fn magnitude_and_places() {
        assert_eq!(exact("1250").magnitude(), 4);
        assert_eq!(exact("0.5").magnitude(), 0);
        assert_eq!(exact("0.0123").magnitude(), -1);
        assert_eq!(Exact::zero().magnitude(), 0);
        assert_eq!(exact("0.5").places_exact(0, 18), Some(1));
        assert_eq!(exact("0.5").places_exact(3, 18), Some(3));
        assert_eq!(Exact::ratio(1, 3).unwrap().places_exact(0, 18), None);
    }
}
