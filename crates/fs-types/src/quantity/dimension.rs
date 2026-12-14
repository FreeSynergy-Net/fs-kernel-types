//! `Dimension`: one dimension of quantities as DATA.
//!
//! Pattern: Value Object - the name, the scale, the allowed units with their exact factors and the display rounding of one
//! dimension. A new dimension is a new entry in the catalog, no code. `admit` is the one way a `Measure` becomes a
//! [`Quantity`] (parse, don't validate). Deviation from the review sketch: the entry holds the factor of each allowed
//! unit (`Quantity::compare` and `convert` take no unit table), filled from the table or from data at load time.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{Quantity, QuantityProblem, ScaleName, UnitFactor, UnitTable};
use crate::{DimensionName, Measure, Rounding, UcumCode, UnitRef};

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    name: DimensionName,
    scale: ScaleName,
    rounding: Rounding,
    units: BTreeMap<UcumCode, UnitFactor>,
}

/// Pattern: Value Object - one dimension as DATA: its name (the UCUM property), its scale, its allowed units with their exact
/// factors and the display rounding. Cheap to clone (the entry is shared).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dimension {
    entry: Arc<Entry>,
}

impl Dimension {
    /// A dimension from its data. Every unit must belong to `name` (the unit's property) and suit the scale.
    ///
    /// # Errors
    /// [`QuantityProblem::WrongDimension`] (a unit of another property), [`QuantityProblem::BadFactor`] (an offset on a scale
    /// without one), [`QuantityProblem::Duplicate`] (a unit twice).
    pub fn new(
        name: DimensionName,
        scale: ScaleName,
        rounding: Rounding,
        units: Vec<(UcumCode, UnitFactor)>,
    ) -> Result<Self, QuantityProblem> {
        let mut held = BTreeMap::new();
        for (code, factor) in units {
            if factor.property() != &name {
                return Err(QuantityProblem::WrongDimension {
                    dimension: name,
                    unit: UnitRef::Ucum(code),
                });
            }
            scale.scale().check_unit(&factor)?;
            if held.insert(code, factor).is_some() {
                return Err(QuantityProblem::Duplicate);
            }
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
            .map(|code| Ok((code.clone(), table.factor(code)?)))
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

    /// The allowed units with their factors, in code order.
    pub fn units(&self) -> impl Iterator<Item = (&UcumCode, &UnitFactor)> {
        self.entry.units.iter()
    }

    /// The factor of an allowed unit.
    #[must_use]
    pub fn factor(&self, code: &UcumCode) -> Option<&UnitFactor> {
        self.entry.units.get(code)
    }

    /// Parse, don't validate: the one way a `Measure` becomes a quantity of this dimension.
    ///
    /// # Errors
    /// [`QuantityProblem::WrongDimension`] when the unit is not a UCUM unit allowed here.
    pub fn admit(&self, measure: Measure) -> Result<Quantity, QuantityProblem> {
        let held = match &measure.unit {
            UnitRef::Ucum(code) => self
                .factor(code)
                .map(|factor| (code.clone(), factor.clone())),
            _ => None,
        };
        match held {
            Some((code, factor)) => Ok(Quantity::admitted(measure, self.clone(), code, factor)),
            None => Err(QuantityProblem::WrongDimension {
                dimension: self.entry.name.clone(),
                unit: measure.unit,
            }),
        }
    }
}
