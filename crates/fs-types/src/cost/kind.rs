//! `CostKind`: one kind of cost as DATA (time, points, money, and whatever a catalog adds).
//!
//! Pattern: Value Object (an entry of the registry [`CostKinds`](super::CostKinds)) with composition. Deviation from "a kind
//! extends a dimension": a cost kind HAS a [`Dimension`], it is not a kind of one; `Dimension` is a data struct and gets no
//! new trait. The kind narrows the units of its dimension and adds the planning rules; [`CostKind::admit`] hands the exact
//! math to the dimension. A new kind is a new entry, no code.

use super::{Cost, CostKindName, CostProblem, EntrySteps, RoleRef, SensitivityName, SumRuleName};
use crate::{Decimal, Dimension, Measure, UnitRef};

/// Pattern: Value Object - the name, the dimension, the allowed units (a subset of the dimension's), the optional steps of
/// ENTERED values, whether lane and actor factors apply, which kinds a rate may derive it from, its sum rule, its
/// sensitivity class and whether it splits by role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostKind {
    name: CostKindName,
    dimension: Dimension,
    units: Vec<UnitRef>,
    steps: Option<EntrySteps>,
    takes_factors: bool,
    may_derive_from: Vec<CostKindName>,
    sum_rule: SumRuleName,
    sensitivity: SensitivityName,
    role_split: bool,
}

impl CostKind {
    /// A kind with factors on (S4), no steps, no derivation and no role split; the `with_*` methods change that.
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
            steps: None,
            takes_factors: true,
            may_derive_from: Vec::new(),
            sum_rule,
            sensitivity,
            role_split: false,
        })
    }

    /// The same kind with steps of ENTERED values (Fibonacci points): a value must equal one of them.
    ///
    /// # Errors
    /// [`CostProblem::EmptySteps`].
    pub fn with_steps(mut self, values: Vec<Decimal>) -> Result<Self, CostProblem> {
        let Some(steps) = EntrySteps::new(values) else {
            return Err(CostProblem::EmptySteps(self.name));
        };
        self.steps = Some(steps);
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

    /// The steps of entered values, when it has some.
    #[must_use]
    pub fn steps(&self) -> Option<&EntrySteps> {
        self.steps.as_ref()
    }

    /// Whether dimension-1 factors of a lane or actor apply to costs of this kind.
    #[must_use]
    #[expect(
        dead_code,
        reason = "read by the LN-7 `factored` method; not public so no caller decides for the kind"
    )]
    pub(crate) fn takes_factors(&self) -> bool {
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
    pub(crate) fn role_split(&self) -> bool {
        self.role_split
    }

    /// Parse, don't validate: the one way a `Measure` becomes a [`Cost`] of this kind. Planned and derived values never pass
    /// here, so they are never snapped to the steps.
    ///
    /// # Errors
    /// [`CostProblem::UnitNotAllowed`], [`CostProblem::RoleNotAllowed`], [`CostProblem::OffSteps`], and the problem of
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
        if self
            .steps
            .as_ref()
            .is_some_and(|steps| !steps.admits(&measure.value))
        {
            return Err(CostProblem::OffSteps {
                kind: self.name.clone(),
                value: measure.value,
            });
        }
        let quantity = self.dimension.admit(measure)?;
        Ok(Cost::admitted(self.name.clone(), quantity, role))
    }
}
