//! `QuantityProblem`: why a measure is no quantity, or why a calculation with quantities has no result.
//!
//! Pattern: Value object - a plain code with the names that explain it as payload, compared by value, never a sentence
//! (ADR 0057); the same shape as [`crate::MathProblem`].

use crate::{DimensionName, MathProblem, TypeProblem, UcumCode, UnitRef};

/// Why a quantity was refused. New codes are appended (`non_exhaustive`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QuantityProblem {
    /// The unit does not belong to the dimension (a mass in a length field, or a unit of another list).
    WrongDimension {
        /// The dimension that was asked.
        dimension: DimensionName,
        /// The unit that does not belong to it.
        unit: UnitRef,
    },
    /// Two quantities of different dimensions cannot be compared, summed or converted into each other.
    OtherDimension {
        /// The dimension of the first.
        left: DimensionName,
        /// The dimension of the second.
        right: DimensionName,
    },
    /// The unit table does not know the unit.
    UnknownUnit(UcumCode),
    /// Two points on an affine scale cannot be added (20 Cel + 20 Cel).
    PointPlusPoint,
    /// Values on a logarithmic scale order, they do not add.
    NotAdditive,
    /// Units with different annotations are different things (`{piece}` against `{carton}`).
    AnnotationMismatch {
        /// The unit of the first.
        left: UnitRef,
        /// The unit of the second.
        right: UnitRef,
    },
    /// The unit has a factor of zero, or an offset on a scale that has none.
    BadFactor(UnitRef),
    /// A dimension entry lists the same unit twice.
    DuplicateUnit(UnitRef),
    /// The registry already holds a dimension of this name.
    DuplicateDimension(DimensionName),
    /// The text of a unit is no UCUM code.
    BadUnit(TypeProblem),
    /// Two currencies cannot be compared, summed or converted into each other: only a dated rate object may derive a value
    /// (later); a quantity never invents a rate.
    NoRate {
        /// The currency of the first.
        from: UnitRef,
        /// The currency of the second.
        to: UnitRef,
    },
    /// The quantity cannot be multiplied by a number: its scale has no true zero (a temperature point in `Cel`, a level in `dB`),
    /// or its unit has an offset. `1.5 * 180 Cel` is not `270 Cel`.
    NotScalable {
        /// The dimension of the quantity.
        dimension: DimensionName,
        /// Its unit.
        unit: UnitRef,
    },
    /// The data of a dimension catalog is unreadable, or names an unknown scale or rounding.
    BadCatalog,
    /// The calculation itself failed (overflow, too many places).
    Math(MathProblem),
}

impl QuantityProblem {
    /// The stable code, as a translation key suffix (`problem.<code>`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::WrongDimension { .. } => "quantity.wrong-dimension",
            Self::OtherDimension { .. } => "quantity.other-dimension",
            Self::UnknownUnit(_) => "quantity.unknown-unit",
            Self::PointPlusPoint => "quantity.point-plus-point",
            Self::NotAdditive => "quantity.not-additive",
            Self::AnnotationMismatch { .. } => "quantity.annotation-mismatch",
            Self::BadFactor(_) => "quantity.bad-factor",
            Self::DuplicateUnit(_) => "quantity.duplicate-unit",
            Self::DuplicateDimension(_) => "quantity.duplicate-dimension",
            Self::BadUnit(_) => "quantity.bad-unit",
            Self::NoRate { .. } => "quantity.no-rate",
            Self::NotScalable { .. } => "quantity.not-scalable",
            Self::BadCatalog => "quantity.bad-catalog",
            Self::Math(_) => "quantity.math",
        }
    }
}

impl From<MathProblem> for QuantityProblem {
    fn from(problem: MathProblem) -> Self {
        Self::Math(problem)
    }
}

impl From<TypeProblem> for QuantityProblem {
    fn from(problem: TypeProblem) -> Self {
        Self::BadUnit(problem)
    }
}

impl std::fmt::Display for QuantityProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "problem.{}", self.code())
    }
}

impl std::error::Error for QuantityProblem {}
