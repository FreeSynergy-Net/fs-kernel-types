//! `CostProblem`: why a measure is no cost, or why costs do not add.
//!
//! Pattern: Value object - a plain code with the names that explain it as payload, compared by value, never a sentence
//! (ADR 0057); the same shape as [`crate::QuantityProblem`], which it wraps where the quantity calculation is the cause.

use super::{CostKindName, RowField};
use crate::{Decimal, DimensionName, QuantityProblem, TypeProblem, UnitRef};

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
    /// The unit is not one this cost kind allows (it may still be one its dimension holds).
    UnitNotAllowed {
        /// The kind that was asked.
        kind: CostKindName,
        /// The unit that is not allowed.
        unit: UnitRef,
    },
    /// A kind may only narrow its dimension: it listed a unit the dimension does not hold.
    UnitNotInDimension {
        /// The kind that was built.
        kind: CostKindName,
        /// The unit the dimension does not hold.
        unit: UnitRef,
    },
    /// A kind that allows no unit.
    NoUnits(CostKindName),
    /// A kind with steps of entered values that lists none.
    EmptySteps(CostKindName),
    /// A role was given to a kind that does not split by role.
    RoleNotAllowed(CostKindName),
    /// The registry already holds a kind of this name.
    DuplicateKind(CostKindName),
    /// The registry holds no kind of this name.
    UnknownKind(CostKindName),
    /// An entered value is not one of the steps of the kind.
    OffSteps {
        /// The kind that was asked.
        kind: CostKindName,
        /// The value that is not one of its steps.
        value: Decimal,
    },
    /// A column of a row is not what it must be (the column is named; nothing falls back to a default).
    Field {
        /// The column.
        field: RowField,
        /// What was wrong with the text.
        problem: TypeProblem,
    },
    /// A row names a dimension the registry does not hold.
    UnknownDimension(DimensionName),
    /// A row says a rate may derive it from a kind the loaded set does not hold.
    UnknownDerivation {
        /// The kind that names it.
        kind: CostKindName,
        /// The kind that is not there.
        from: CostKindName,
    },
}

impl CostProblem {
    /// The stable code, as a translation key suffix (`problem.<code>`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Quantity(_) => "cost.quantity",
            Self::UnitsDiffer { .. } => "cost.units-differ",
            Self::UnitNotAllowed { .. } => "cost.unit-not-allowed",
            Self::UnitNotInDimension { .. } => "cost.unit-not-in-dimension",
            Self::NoUnits(_) => "cost.no-units",
            Self::EmptySteps(_) => "cost.empty-steps",
            Self::RoleNotAllowed(_) => "cost.role-not-allowed",
            Self::DuplicateKind(_) => "cost.duplicate-kind",
            Self::UnknownKind(_) => "cost.unknown-kind",
            Self::OffSteps { .. } => "cost.off-steps",
            Self::Field { .. } => "cost.bad-field",
            Self::UnknownDimension(_) => "cost.unknown-dimension",
            Self::UnknownDerivation { .. } => "cost.unknown-derivation",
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
