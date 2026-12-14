//! `CostProblem`: why a measure is no cost, or why costs do not add.
//!
//! Pattern: Value object - a plain code with the names that explain it as payload, compared by value, never a sentence
//! (ADR 0057); the same shape as [`crate::QuantityProblem`], which it wraps where the quantity calculation is the cause.

use crate::{QuantityProblem, UnitRef};

/// Why a cost was refused. New codes are appended (`non_exhaustive`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CostProblem {
    /// The quantity calculation or the dimension refused (another dimension, an unknown unit, no rate between currencies).
    Quantity(QuantityProblem),
    /// The sum rule `same-unit-only` met two different units.
    UnitsDiffer {
        /// The unit of the first.
        left: UnitRef,
        /// The unit of the second.
        right: UnitRef,
    },
}

impl CostProblem {
    /// The stable code, as a translation key suffix (`problem.<code>`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Quantity(_) => "cost.quantity",
            Self::UnitsDiffer { .. } => "cost.units-differ",
        }
    }
}

impl From<QuantityProblem> for CostProblem {
    fn from(problem: QuantityProblem) -> Self {
        Self::Quantity(problem)
    }
}

impl std::fmt::Display for CostProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "problem.{}", self.code())
    }
}

impl std::error::Error for CostProblem {}
