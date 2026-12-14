//! `Dimension`: one dimension of quantities as DATA.
//!
//! Pattern: Value Object - the name, the scale, the allowed units with their exact factors and the display rounding of one
//! dimension. A new dimension is a new entry in the catalog, no code. `admit` is the one way a `Measure` becomes a
//! [`Quantity`] (parse, don't validate). Deviation from the review sketch: the entry holds the factor of each allowed
//! unit (`Quantity::compare` and `convert` take no unit table), filled from the table or from data at load time.

use std::sync::Arc;

use super::{Quantity, QuantityProblem, ScaleName, UnitFactor, UnitTable};
use crate::{CheckedName, DimensionName, Measure, Rounding, UcumCode, UnitRef};

/// The one dimension that holds the units of the `iso4217:` list (a fact of the list, not a policy).
pub const CURRENCY_DIMENSION: &str = "currency";

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    name: DimensionName,
    scale: ScaleName,
    rounding: Rounding,
    units: Vec<(UnitRef, UnitFactor)>,
}

/// Pattern: Value Object - one dimension as DATA: its name (the UCUM property), its scale, its allowed units with their exact
/// factors and the display rounding. Cheap to clone (the entry is shared).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dimension {
    entry: Arc<Entry>,
}

impl Dimension {
    /// A dimension from its data. Every unit is a UCUM unit, a currency (`iso4217:`) or a unit of our own (an IRI), belongs to `name` (the unit's
    /// property) and suits the scale; the order of the entry is kept.
    ///
    /// # Errors
    /// [`QuantityProblem::WrongDimension`] (a unit of another property, or of another list), [`QuantityProblem::BadFactor`]
    /// (an offset on a scale without one), [`QuantityProblem::DuplicateUnit`].
    pub fn new(
        name: DimensionName,
        scale: ScaleName,
        rounding: Rounding,
        units: Vec<(UnitRef, UnitFactor)>,
    ) -> Result<Self, QuantityProblem> {
        let mut held: Vec<(UnitRef, UnitFactor)> = Vec::with_capacity(units.len());
        for (unit, factor) in units {
            let listed = match unit {
                // No UCUM property `currency` exists: a UCUM unit is never money.
                UnitRef::Ucum(_) => name.as_str() != CURRENCY_DIMENSION,
                UnitRef::Own(_) => true,
                // The iso4217 list is the units of the dimension of money, and of no other.
                UnitRef::Currency(_) => name.as_str() == CURRENCY_DIMENSION,
                _ => false,
            };
            if !listed || factor.property() != &name {
                return Err(QuantityProblem::WrongDimension {
                    dimension: name,
                    unit,
                });
            }
            scale.scale().check_unit(&unit, &factor)?;
            if held.iter().any(|(known, _)| known == &unit) {
                return Err(QuantityProblem::DuplicateUnit(unit));
            }
            held.push((unit, factor));
        }
        Ok(Self {
            entry: Arc::new(Entry {
                name,
                scale,
                rounding,
                units: held,
            }),
        })
    }

    /// A dimension whose allowed units are asked from the unit table (the usual way: the entry lists codes only).
    ///
    /// # Errors
    /// The problems of [`UnitTable::factor`] and of [`Dimension::new`].
    pub fn from_table(
        name: DimensionName,
        scale: ScaleName,
        rounding: Rounding,
        allowed: &[UcumCode],
        table: &dyn UnitTable,
    ) -> Result<Self, QuantityProblem> {
        let units = allowed
            .iter()
            .map(|code| Ok((UnitRef::Ucum(code.clone()), table.factor(code)?)))
            .collect::<Result<Vec<_>, QuantityProblem>>()?;
        Self::new(name, scale, rounding, units)
    }

    /// The name of the dimension.
    #[must_use]
    pub fn name(&self) -> &DimensionName {
        &self.entry.name
    }

    /// The scale it counts on.
    #[must_use]
    pub fn scale(&self) -> ScaleName {
        self.entry.scale
    }

    /// The rule that cuts a converted or summed value to the places it is stored in.
    #[must_use]
    pub fn rounding(&self) -> Rounding {
        self.entry.rounding
    }

    /// The allowed units with their factors, in the order of the entry.
    pub fn units(&self) -> impl Iterator<Item = (&UnitRef, &UnitFactor)> {
        self.entry.units.iter().map(|(unit, factor)| (unit, factor))
    }

    /// The factor of an allowed unit.
    #[must_use]
    pub fn factor(&self, unit: &UnitRef) -> Option<&UnitFactor> {
        self.entry
            .units
            .iter()
            .find(|(known, _)| known == unit)
            .map(|(_, factor)| factor)
    }

    /// Parse, don't validate: the one way a `Measure` becomes a quantity of this dimension.
    ///
    /// # Errors
    /// [`QuantityProblem::WrongDimension`] when the unit is a Recommendation 20 unit, or one this entry does not hold (a
    /// currency is held only by an entry that lists it).
    pub fn admit(&self, measure: Measure) -> Result<Quantity, QuantityProblem> {
        match self.factor(&measure.unit).cloned() {
            Some(factor) => Ok(Quantity::admitted(measure, self.clone(), factor)),
            None => Err(QuantityProblem::WrongDimension {
                dimension: self.entry.name.clone(),
                unit: measure.unit,
            }),
        }
    }
}
