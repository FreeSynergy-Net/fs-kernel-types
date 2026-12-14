//! `Measure`: an amount: a `Decimal` and the unit it counts in.
//!
//! Pattern: Value object – Valueflows `Measure` (`hasNumericalValue` + `hasUnit`). One type for quantities and money:
//! money is a `Measure` whose unit is a currency (ISO 4217), so there is no second amount type next to it.
//!
//! Adding and subtracting need the same unit, otherwise [`MathProblem::UnitMismatch`]; there is no conversion here
//! (rates are data of a catalogue, not a guess of this type). Text parts for AS2 and JSON-LD: the value as a string
//! (`"12.50"`, never a float) and the unit text of [`UnitRef`].

use crate::{Decimal, MathProblem, TypeProblem, UnitRef};

/// A number with its unit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Measure {
    /// The number.
    pub value: Decimal,
    /// What it counts in.
    pub unit: UnitRef,
}

impl Measure {
    /// A number in a unit.
    #[must_use]
    pub fn new(value: Decimal, unit: UnitRef) -> Self {
        Self { value, unit }
    }

    /// Whether the unit is a currency, so the measure is money.
    #[must_use]
    pub fn is_money(&self) -> bool {
        self.unit.is_currency()
    }

    /// `self + rhs`, exact, same unit.
    ///
    /// # Errors
    /// [`MathProblem::UnitMismatch`], or the problem of [`Decimal::checked_add`].
    pub fn checked_add(&self, rhs: &Self) -> Result<Self, MathProblem> {
        self.same_unit(rhs)?;
        Ok(Self::new(
            self.value.checked_add(&rhs.value)?,
            self.unit.clone(),
        ))
    }

    /// `self - rhs`, exact, same unit.
    ///
    /// # Errors
    /// [`MathProblem::UnitMismatch`], or the problem of [`Decimal::checked_sub`].
    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, MathProblem> {
        self.same_unit(rhs)?;
        Ok(Self::new(
            self.value.checked_sub(&rhs.value)?,
            self.unit.clone(),
        ))
    }

    /// `self * factor` (a count, a rate): the same unit, the scales add up, exact.
    ///
    /// # Errors
    /// The problem of [`Decimal::checked_mul`].
    pub fn scaled(&self, factor: &Decimal) -> Result<Self, MathProblem> {
        Ok(Self::new(
            self.value.checked_mul(factor)?,
            self.unit.clone(),
        ))
    }

    /// Order two measures of the same unit.
    ///
    /// # Errors
    /// [`MathProblem::UnitMismatch`].
    pub fn compare(&self, rhs: &Self) -> Result<std::cmp::Ordering, MathProblem> {
        self.same_unit(rhs)?;
        Ok(self.value.cmp(&rhs.value))
    }

    /// The two text parts: the value (`"12.50"`) and the unit (`"iso4217:EUR"`).
    #[must_use]
    pub fn to_parts(&self) -> (String, String) {
        (self.value.to_string(), self.unit.canonical())
    }

    /// Read the two text parts of [`Measure::to_parts`].
    ///
    /// # Errors
    /// The problem of [`Decimal::parse`] or [`UnitRef::parse`].
    pub fn from_parts(value: &str, unit: &str) -> Result<Self, TypeProblem> {
        Ok(Self::new(Decimal::parse(value)?, UnitRef::parse(unit)?))
    }

    fn same_unit(&self, rhs: &Self) -> Result<(), MathProblem> {
        if self.unit == rhs.unit {
            Ok(())
        } else {
            Err(MathProblem::UnitMismatch)
        }
    }
}

/// Typed as `<number> <unit>` (`12.50 iso4217:EUR`, `500 ucum:g`); the canonical text is the same with the number and unit in
/// canonical form. A unit that is no member of a unit list is an own unit by IRI, so an unknown word is refused.
impl crate::BasicValue for Measure {
    const KIND: crate::types_capnp::BasicType = crate::types_capnp::BasicType::Measure;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let (value, unit) = typed
            .trim()
            .split_once(char::is_whitespace)
            .ok_or(TypeProblem::Empty)?;
        Self::from_parts(value, unit.trim())
    }

    fn canonical(&self) -> String {
        let (value, unit) = self.to_parts();
        format!("{value} {unit}")
    }
}
