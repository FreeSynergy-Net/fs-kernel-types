//! `MathProblem`: why a calculation with a `Decimal` or a `Measure` has no result.
//!
//! Pattern: Value object – a plain code, compared by value, never a sentence (ADR 0057); the same shape as
//! [`crate::TypeProblem`], for calculating instead of reading.
//!
//! A calculation either gives the exact result or one of these. It never rounds by itself and never wraps around.

/// Why a calculation failed. New codes are appended (`non_exhaustive`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MathProblem {
    /// The result does not fit the 64-bit number of a `Decimal`.
    Overflow,
    /// More decimal places than a `Decimal` holds (at most `Decimal::MAX_SCALE`).
    Scale,
    /// Division by zero.
    DivideByZero,
    /// Two measures of different units cannot be added, subtracted or compared.
    UnitMismatch,
}

impl MathProblem {
    /// The stable code, as a translation key suffix (`problem.<code>`).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Overflow => "math.overflow",
            Self::Scale => "math.scale",
            Self::DivideByZero => "math.divide-by-zero",
            Self::UnitMismatch => "math.unit-mismatch",
        }
    }
}

impl std::fmt::Display for MathProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "problem.{}", self.code())
    }
}

impl std::error::Error for MathProblem {}
