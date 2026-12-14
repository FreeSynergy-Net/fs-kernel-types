//! `Quantity`: a `Measure` proven to be of one dimension.
//!
//! Pattern: Value Object - the measure as entered (never changed, never stored twice in another unit) and the dimension it
//! was admitted to. Compare, sum and convert are exact (`Exact`); a value that is stored or shown again is cut once, with
//! the rounding rule of the dimension, to the places the entered value had.

use std::cmp::Ordering;

use super::{Difference, Dimension, Exact, QuantityProblem, UnitFactor};
use crate::{DimensionName, Measure, UcumCode, UnitRef};

/// Pattern: Value Object - a [`Measure`] proven to be of one dimension (only [`Dimension::admit`] builds one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    measure: Measure,
    dimension: Dimension,
    code: UcumCode,
    factor: UnitFactor,
}

impl Quantity {
    /// Only [`Dimension::admit`] calls this, with a unit the dimension holds.
    pub(super) fn admitted(
        measure: Measure,
        dimension: Dimension,
        code: UcumCode,
        factor: UnitFactor,
    ) -> Self {
        Self {
            measure,
            dimension,
            code,
            factor,
        }
    }

    /// The measure as entered.
    #[must_use]
    pub fn measure(&self) -> &Measure {
        &self.measure
    }

    /// The dimension it was admitted to.
    #[must_use]
    pub fn dimension(&self) -> &DimensionName {
        self.dimension.name()
    }

    /// The value in the base unit of the dimension, exact.
    #[must_use]
    pub fn base(&self) -> Exact {
        self.dimension
            .scale()
            .scale()
            .to_base(&self.measure.value, &self.factor)
    }

    /// The value in the unit `to`, exact (no rounding; a displayed value is never fed back).
    ///
    /// # Errors
    /// [`QuantityProblem::WrongDimension`] (`to` is not allowed here), [`QuantityProblem::AnnotationMismatch`].
    pub fn exact_in(&self, to: &UcumCode) -> Result<Exact, QuantityProblem> {
        let target = self.target(to)?;
        Ok(self
            .dimension
            .scale()
            .scale()
            .from_base(&self.base(), target))
    }

    /// Order two quantities of the same dimension, exact, across units.
    ///
    /// # Errors
    /// [`QuantityProblem::OtherDimension`], [`QuantityProblem::AnnotationMismatch`].
    pub fn compare(&self, other: &Self) -> Result<Ordering, QuantityProblem> {
        self.same_kind(other)?;
        Ok(self.base().cmp(&other.base()))
    }

    /// `self + other`, in the unit of `self`, cut once to the places `self` had.
    ///
    /// # Errors
    /// The problems of [`Quantity::compare`], and [`QuantityProblem::PointPlusPoint`] or [`QuantityProblem::NotAdditive`]
    /// from the scale.
    pub fn sum(&self, other: &Self) -> Result<Self, QuantityProblem> {
        self.same_kind(other)?;
        let scale = self.dimension.scale().scale();
        let total = scale.add(&self.base(), &other.base(), Difference::Point)?;
        self.in_own_unit(&total)
    }

    /// `self` moved by `step`, a difference between two points of the same dimension (20 Cel and a step of 5 K is 25 Cel).
    /// The offset of the unit of `step` does not apply to it.
    ///
    /// # Errors
    /// The problems of [`Quantity::sum`], except that a step may be added to an affine point.
    pub fn moved_by(&self, step: &Self) -> Result<Self, QuantityProblem> {
        self.same_kind(step)?;
        let scale = self.dimension.scale().scale();
        let delta = scale.to_base(&step.measure.value, &step.factor.as_difference());
        let total = scale.add(&self.base(), &delta, Difference::Delta)?;
        self.in_own_unit(&total)
    }

    /// The same quantity in the unit `to`, cut once to the places of the entered value.
    ///
    /// # Errors
    /// The problems of [`Quantity::exact_in`], and [`QuantityProblem::Math`] when the result does not fit.
    pub fn convert(&self, to: &UcumCode) -> Result<Self, QuantityProblem> {
        let target = self.target(to)?.clone();
        let exact = self.exact_in(to)?;
        self.cut(&exact, to.clone(), target)
    }

    fn target(&self, to: &UcumCode) -> Result<&UnitFactor, QuantityProblem> {
        if !self.code.same_annotations(to) {
            return Err(QuantityProblem::AnnotationMismatch {
                left: self.code.clone(),
                right: to.clone(),
            });
        }
        self.dimension
            .factor(to)
            .ok_or_else(|| QuantityProblem::WrongDimension {
                dimension: self.dimension.name().clone(),
                unit: UnitRef::Ucum(to.clone()),
            })
    }

    fn same_kind(&self, other: &Self) -> Result<(), QuantityProblem> {
        if self.dimension.name() != other.dimension.name() {
            return Err(QuantityProblem::OtherDimension {
                left: self.dimension.name().clone(),
                right: other.dimension.name().clone(),
            });
        }
        if self.code.same_annotations(&other.code) {
            Ok(())
        } else {
            Err(QuantityProblem::AnnotationMismatch {
                left: self.code.clone(),
                right: other.code.clone(),
            })
        }
    }

    fn in_own_unit(&self, base: &Exact) -> Result<Self, QuantityProblem> {
        let exact = self.dimension.scale().scale().from_base(base, &self.factor);
        self.cut(&exact, self.code.clone(), self.factor.clone())
    }

    fn cut(
        &self,
        exact: &Exact,
        code: UcumCode,
        factor: UnitFactor,
    ) -> Result<Self, QuantityProblem> {
        let value = exact.to_decimal(self.measure.value.scale(), self.dimension.rounding())?;
        Ok(Self::admitted(
            Measure::new(value, UnitRef::Ucum(code.clone())),
            self.dimension.clone(),
            code,
            factor,
        ))
    }
}
