//! `CostKind`: one kind of cost as DATA (time, points, money, and whatever a catalog adds).
//!
//! Pattern: Value Object (an entry of the registry [`CostKinds`](super::CostKinds)) with composition. Deviation from "a kind
//! extends a dimension": a cost kind HAS a [`Dimension`], it is not a kind of one; `Dimension` is a data struct and gets no
//! new trait. The kind narrows the units of its dimension and adds the planning rules; [`CostKind::admit`] hands the exact
//! math to the dimension. A new kind is a new entry, no code.

use super::{Cost, CostKindName, CostProblem, RoleRef, SensitivityName, SumRuleName};
use crate::{Decimal, Dimension, Exact, Measure, UnitRef};

/// Pattern: Value Object - the name, the dimension, the allowed units (a subset of the dimension's), the optional scale of
/// ENTERED values, whether lane and actor factors apply, which kinds a rate may derive it from, its sum rule, its
/// sensitivity class and whether it splits by role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostKind {
    name: CostKindName,
    dimension: Dimension,
    units: Vec<UnitRef>,
    scale: Option<Vec<Decimal>>,
    takes_factors: bool,
    may_derive_from: Vec<CostKindName>,
    sum_rule: SumRuleName,
    sensitivity: SensitivityName,
    role_split: bool,
}

impl CostKind {
    /// A kind with factors on (S4), no scale, no derivation and no role split; the `with_*` methods change that.
    ///
    /// # Errors
    /// [`CostProblem::NoUnits`] (a kind that allows no unit), [`CostProblem::UnitNotInDimension`] (a unit the dimension does
    /// not hold: a kind may only narrow).
    pub fn new(
        name: CostKindName,
        dimension: Dimension,
        units: Vec<UnitRef>,
        sum_rule: SumRuleName,
        sensitivity: SensitivityName,
    ) -> Result<Self, CostProblem> {
        if units.is_empty() {
            return Err(CostProblem::NoUnits(name));
        }
        if let Some(stray) = units.iter().find(|unit| dimension.factor(unit).is_none()) {
            return Err(CostProblem::UnitNotInDimension {
                kind: name,
                unit: stray.clone(),
            });
        }
        Ok(Self {
            name,
            dimension,
            units,
            scale: None,
            takes_factors: true,
            may_derive_from: Vec::new(),
            sum_rule,
            sensitivity,
            role_split: false,
        })
    }

    /// The same kind with a scale of ENTERED values (Fibonacci points): a value must equal one of them.
    ///
    /// # Errors
    /// [`CostProblem::EmptyScale`].
    pub fn with_scale(mut self, values: Vec<Decimal>) -> Result<Self, CostProblem> {
        if values.is_empty() {
            return Err(CostProblem::EmptyScale(self.name));
        }
        self.scale = Some(values);
        Ok(self)
    }

    /// The same kind, lane and actor factors do not apply to it (a fixed price).
    #[must_use]
    pub fn without_factors(mut self) -> Self {
        self.takes_factors = false;
        self
    }

    /// The same kind, costs of it may carry a role.
    #[must_use]
    pub fn with_role_split(mut self) -> Self {
        self.role_split = true;
        self
    }

    /// The same kind, a rate may derive it from these kinds (Money from Time).
    #[must_use]
    pub fn deriving_from(mut self, kinds: Vec<CostKindName>) -> Self {
        self.may_derive_from = kinds;
        self
    }

    /// The name of the kind.
    #[must_use]
    pub fn name(&self) -> &CostKindName {
        &self.name
    }

    /// The dimension it holds.
    #[must_use]
    pub fn dimension(&self) -> &Dimension {
        &self.dimension
    }

    /// The units it allows, in the order of the entry.
    #[must_use]
    pub fn units(&self) -> &[UnitRef] {
        &self.units
    }

    /// The scale of entered values, when it has one.
    #[must_use]
    pub fn scale(&self) -> Option<&[Decimal]> {
        self.scale.as_deref()
    }

    /// Whether dimension-1 factors of a lane or actor apply to costs of this kind.
    #[must_use]
    pub fn takes_factors(&self) -> bool {
        self.takes_factors
    }

    /// The kinds a rate may derive this kind from.
    #[must_use]
    pub fn may_derive_from(&self) -> &[CostKindName] {
        &self.may_derive_from
    }

    /// The rule its costs add up by.
    #[must_use]
    pub fn sum_rule(&self) -> SumRuleName {
        self.sum_rule
    }

    /// The sensitivity class (a name; the door enforces what it means).
    #[must_use]
    pub fn sensitivity(&self) -> &SensitivityName {
        &self.sensitivity
    }

    /// Whether a cost of this kind may carry a role.
    #[must_use]
    pub fn role_split(&self) -> bool {
        self.role_split
    }

    /// Parse, don't validate: the one way a `Measure` becomes a [`Cost`] of this kind. Planned and derived values never pass
    /// here, so they are never snapped to the scale.
    ///
    /// # Errors
    /// [`CostProblem::UnitNotAllowed`], [`CostProblem::RoleNotAllowed`], [`CostProblem::OffScale`], and the problem of
    /// [`Dimension::admit`] as [`CostProblem::Quantity`].
    pub fn admit(&self, measure: Measure, role: Option<RoleRef>) -> Result<Cost, CostProblem> {
        if !self.units.contains(&measure.unit) {
            return Err(CostProblem::UnitNotAllowed {
                kind: self.name.clone(),
                unit: measure.unit,
            });
        }
        if role.is_some() && !self.role_split {
            return Err(CostProblem::RoleNotAllowed(self.name.clone()));
        }
        if let Some(scale) = &self.scale {
            let entered = Exact::from_decimal(&measure.value);
            if !scale.iter().any(|v| Exact::from_decimal(v) == entered) {
                return Err(CostProblem::OffScale {
                    kind: self.name.clone(),
                    value: measure.value,
                });
            }
        }
        let quantity = self.dimension.admit(measure)?;
        Ok(Cost::admitted(self.name.clone(), quantity, role))
    }
}
