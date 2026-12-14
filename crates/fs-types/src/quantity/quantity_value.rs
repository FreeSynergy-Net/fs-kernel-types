//! `Quantity`: a `Measure` proven to be of one dimension.
//!
//! Pattern: Value Object - the measure as entered (never changed, never stored twice in another unit) and the dimension it
//! was admitted to. Compare, sum and convert are exact (`Exact`); a value that is stored or shown again is cut once, with
//! the rounding rule of the dimension, to the places that keep what it had (`places.rs`: never less than the operands had).

use std::cmp::Ordering;

use super::places::{Operand, keep};
use super::{CURRENCY_DIMENSION, Difference, Dimension, Exact, QuantityProblem, UnitFactor};
use crate::{CheckedName, DimensionName, Measure, UnitRef};

/// Pattern: Value Object - a [`Measure`] proven to be of one dimension (only [`Dimension::admit`] builds one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quantity {
    measure: Measure,
    dimension: Dimension,
    factor: UnitFactor,
}

impl Quantity {
    /// Only [`Dimension::admit`] calls this, with a unit the dimension holds.
    pub(super) fn admitted(measure: Measure, dimension: Dimension, factor: UnitFactor) -> Self {
        Self {
            measure,
            dimension,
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
    pub fn exact_in(&self, to: &UnitRef) -> Result<Exact, QuantityProblem> {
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

    /// `self + other`, in the unit of `self`, cut once to the places that keep both values (never fewer than either had).
    ///
    /// # Errors
    /// The problems of [`Quantity::compare`], and [`QuantityProblem::PointPlusPoint`] or [`QuantityProblem::NotAdditive`]
    /// from the scale.
    pub fn sum(&self, other: &Self) -> Result<Self, QuantityProblem> {
        self.same_kind(other)?;
        let scale = self.dimension.scale().scale();
        let total = scale.add(&self.base(), &other.base(), Difference::Point)?;
        self.in_own_unit(&total, other)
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
        self.in_own_unit(&total, step)
    }

    /// The same quantity in the unit `to`, cut once to the places that keep the value (`500 g` is `0.5 kg`).
    ///
    /// # Errors
    /// The problems of [`Quantity::exact_in`], and [`QuantityProblem::Math`] when the result does not fit.
    pub fn convert(&self, to: &UnitRef) -> Result<Self, QuantityProblem> {
        let target = self.target(to)?.clone();
        let exact = self.exact_in(to)?;
        let own = Operand {
            entered: self.measure.value,
            in_result_unit: exact.clone(),
        };
        self.cut(&exact, &[own], to.clone(), target)
    }

    /// The quantity times a pure number, exact: `1.5 * 250 g` is `375 g`, in the unit of `self`, of the same dimension. Cut once,
    /// with the rounding rule of the dimension, to the places that keep what the entered value had (the same rule as
    /// [`Quantity::convert`]; data of the dimension). Only for a quantity on a ratio scale; money counts (a price times three).
    ///
    /// # Errors
    /// [`QuantityProblem::NotScalable`] when the scale of the dimension has no true zero or the unit has an offset (a temperature
    /// point, a level), [`QuantityProblem::Math`] when the result does not fit.
    pub fn scaled(&self, by: &Exact) -> Result<Self, QuantityProblem> {
        let ratio = self.dimension.scale().scale().scales_by_ratio();
        if !ratio || !self.factor.offset().is_zero() {
            return Err(QuantityProblem::NotScalable {
                dimension: self.dimension.name().clone(),
                unit: self.measure.unit.clone(),
            });
        }
        let entered = Exact::from_decimal(&self.measure.value);
        let own = Operand {
            entered: self.measure.value,
            in_result_unit: entered.clone(),
        };
        self.cut(
            &entered.times(by),
            &[own],
            self.measure.unit.clone(),
            self.factor.clone(),
        )
    }

    fn target(&self, to: &UnitRef) -> Result<&UnitFactor, QuantityProblem> {
        self.same_currency(to)?;
        if !self.measure.unit.same_annotations(to) {
            return Err(QuantityProblem::AnnotationMismatch {
                left: self.measure.unit.clone(),
                right: to.clone(),
            });
        }
        self.dimension
            .factor(to)
            .ok_or_else(|| QuantityProblem::WrongDimension {
                dimension: self.dimension.name().clone(),
                unit: to.clone(),
            })
    }

    /// In the dimension of money two different units (a currency or a unit of our own) have no exact factor between them: refused with a typed reason, never a guessed rate.
    fn same_currency(&self, other: &UnitRef) -> Result<(), QuantityProblem> {
        let money = self.dimension.name().as_str() == CURRENCY_DIMENSION;
        if money && &self.measure.unit != other {
            return Err(QuantityProblem::NoRate {
                from: self.measure.unit.clone(),
                to: other.clone(),
            });
        }
        Ok(())
    }

    fn same_kind(&self, other: &Self) -> Result<(), QuantityProblem> {
        if self.dimension.name() != other.dimension.name() {
            return Err(QuantityProblem::OtherDimension {
                left: self.dimension.name().clone(),
                right: other.dimension.name().clone(),
            });
        }
        self.same_currency(&other.measure.unit)?;
        if self.measure.unit.same_annotations(&other.measure.unit) {
            Ok(())
        } else {
            Err(QuantityProblem::AnnotationMismatch {
                left: self.measure.unit.clone(),
                right: other.measure.unit.clone(),
            })
        }
    }

    fn in_own_unit(&self, base: &Exact, other: &Self) -> Result<Self, QuantityProblem> {
        let scale = self.dimension.scale().scale();
        let exact = scale.from_base(base, &self.factor);
        let operands = [
            Operand {
                entered: self.measure.value,
                in_result_unit: Exact::from_decimal(&self.measure.value),
            },
            Operand {
                entered: other.measure.value,
                in_result_unit: scale.from_base(&other.base(), &self.factor),
            },
        ];
        self.cut(
            &exact,
            &operands,
            self.measure.unit.clone(),
            self.factor.clone(),
        )
    }

    /// The one place a value is cut: to the places that keep what every operand had.
    fn cut(
        &self,
        exact: &Exact,
        operands: &[Operand],
        unit: UnitRef,
        factor: UnitFactor,
    ) -> Result<Self, QuantityProblem> {
        let value = keep(exact, operands, self.dimension.rounding())?;
        Ok(Self::admitted(
            Measure::new(value, unit),
            self.dimension.clone(),
            factor,
        ))
    }
}
