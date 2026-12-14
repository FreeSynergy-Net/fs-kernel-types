//! `UnitFactor`: how one unit reaches the base unit of its dimension.
//!
//! Pattern: Value Object - the exact factor and offset of one unit (`base = value * factor + offset`), and the dimension
//! (UCUM property) the unit belongs to. It comes from the unit table (UCUM) or from data (a local unit with factor and
//! source); both reach the same exact base (cut units T10). Never zero in the factor, so the way back always exists.

use super::Exact;
use crate::{DimensionName, MathProblem};

/// Pattern: Value Object - factor, offset and dimension of one unit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct UnitFactor {
    property: DimensionName,
    factor: Exact,
    inverse: Exact,
    offset: Exact,
}

impl UnitFactor {
    /// A unit of `property` with `base = value * factor + offset`.
    ///
    /// # Errors
    /// [`MathProblem::DivideByZero`] when `factor` is zero (the way back would not exist); the caller that reads the
    /// factor knows the unit and names it. `QuantityProblem::BadFactor` is the offset case only.
    pub fn new(property: DimensionName, factor: Exact, offset: Exact) -> Result<Self, MathProblem> {
        let inverse = Exact::one().divided_by(&factor)?;
        Ok(Self {
            property,
            factor,
            inverse,
            offset,
        })
    }

    /// The dimension this unit belongs to (the UCUM `property`).
    #[must_use]
    pub fn property(&self) -> &DimensionName {
        &self.property
    }

    /// The factor to the base unit.
    #[must_use]
    pub fn factor(&self) -> &Exact {
        &self.factor
    }

    /// One divided by the factor, kept so the way back never divides.
    #[must_use]
    pub fn inverse(&self) -> &Exact {
        &self.inverse
    }

    /// The offset to the base unit (zero except on an affine scale).
    #[must_use]
    pub fn offset(&self) -> &Exact {
        &self.offset
    }

    /// The same unit read as a difference between two points: the offset does not apply.
    #[must_use]
    pub fn as_difference(&self) -> Self {
        Self {
            offset: Exact::zero(),
            ..self.clone()
        }
    }
}
