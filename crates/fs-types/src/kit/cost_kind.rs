//! The conformance check of cost kinds: what every entry of a [`CostKinds`] keeps, run by the test of each registry and by
//! every module that loads one (planning).
//!
//! Pattern: Specification - one check (rows C1 to C6 of the plan LN-5), run over every kind against the [`Dimensions`] the host
//! loaded it with. Nothing in it is a list of kinds or units: the rows read the entries they are given. The rules of a
//! sensitivity class (`pay`) are NOT checked here; the door enforces them (LN-6) and tests them in its own crate.
//! C3 and C4 ask the kind itself ([`CostKind::admit`]) and cannot be broken by data, only by code: they guard the code of
//! `admit` and every future kind that replaces it.

use crate::{
    BasicValue, Cost, CostKind, CostKindName, CostKinds, CostProblem, Decimal, Dimension,
    Dimensions, Measure, Reference, RoleRef, SumRuleName, UnitRef,
};

/// Which row is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CostKindRule {
    /// C1: the host holds no dimension of this name, or its units or factors differ from the kind's copy.
    Dimension,
    /// C2: a unit the kind allows (with a value of its steps, when it has one) is not admitted by the kind or by the host's
    /// dimension.
    Admits,
    /// C3: a unit outside the kind is not refused as not allowed.
    Outside,
    /// C4: a role is accepted by a kind that does not split by role, or refused by one that does.
    Role,
    /// C5: the sum rule does not fit the kind's units (it fails where it must add, or adds where it must refuse).
    SumRule,
    /// C6: `may_derive_from` names a kind that is not in the registry, or the kind itself.
    Derivation,
}

/// Pattern: Value Object - one broken row.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CostFault {
    /// The row.
    pub rule: CostKindRule,
    /// The kind that broke it.
    pub kind: CostKindName,
}

/// A role no catalog holds: only the kit asks `admit` with it.
const PROBE_ROLE: &str = "urn:fs:kit:cost-kind:role";
/// A unit no dimension holds: only the kit asks `admit` with it.
const PROBE_UNIT: &str = "urn:fs:kit:cost-kind:unit";

/// Runs the rows over every kind of `kinds`, against the `dimensions` the host loaded it with. Empty answer = green.
#[must_use]
pub fn run(kinds: &CostKinds, dimensions: &Dimensions) -> Vec<CostFault> {
    let mut faults = Vec::new();
    for kind in kinds.iter() {
        let host = dimensions.get(kind.dimension().name());
        let rows = [
            (CostKindRule::Dimension, dimension_ok(kind, host)),
            (CostKindRule::Admits, admits_ok(kind, host)),
            (CostKindRule::Outside, outside_ok(kind)),
            (CostKindRule::Role, role_ok(kind)),
            (CostKindRule::SumRule, sum_rule_ok(kind)),
            (CostKindRule::Derivation, derivation_ok(kind, kinds)),
        ];
        faults.extend(
            rows.into_iter()
                .filter(|(_, ok)| !ok)
                .map(|(rule, _)| CostFault {
                    rule,
                    kind: kind.name().clone(),
                }),
        );
    }
    faults
}

/// A value the kind must accept: the first of its steps, else `1`.
fn sample(kind: &CostKind, unit: &UnitRef) -> Measure {
    let value = kind
        .steps()
        .and_then(|steps| steps.values().first())
        .copied()
        .unwrap_or_else(|| Decimal::parse("1").expect("`1` is a decimal"));
    Measure::new(value, unit.clone())
}

fn dimension_ok(kind: &CostKind, host: Option<&Dimension>) -> bool {
    host.is_some_and(|host| {
        kind.units().iter().all(|unit| {
            host.factor(unit).is_some() && host.factor(unit) == kind.dimension().factor(unit)
        })
    })
}

fn admits_ok(kind: &CostKind, host: Option<&Dimension>) -> bool {
    kind.units().iter().all(|unit| {
        let measure = sample(kind, unit);
        kind.admit(measure.clone(), None).is_ok() && host.is_some_and(|h| h.admit(measure).is_ok())
    })
}

fn outside_ok(kind: &CostKind) -> bool {
    let foreign = Reference::parse(PROBE_UNIT).ok().map(UnitRef::Own);
    let stray = kind
        .dimension()
        .units()
        .map(|(unit, _)| unit.clone())
        .filter(|unit| !kind.units().contains(unit))
        .chain(foreign);
    let Some(first) = kind.units().first() else {
        return false;
    };
    stray.into_iter().all(|unit| {
        let measure = Measure::new(sample(kind, first).value, unit);
        matches!(
            kind.admit(measure, None),
            Err(CostProblem::UnitNotAllowed { .. })
        )
    })
}

fn role_ok(kind: &CostKind) -> bool {
    let (Some(first), Ok(id)) = (kind.units().first(), Reference::parse(PROBE_ROLE)) else {
        return false;
    };
    let got = kind.admit(sample(kind, first), Some(RoleRef::new(id)));
    if kind.role_split() {
        got.is_ok()
    } else {
        matches!(got, Err(CostProblem::RoleNotAllowed(_)))
    }
}

fn sum_rule_ok(kind: &CostKind) -> bool {
    let costs: Vec<Cost> = kind
        .units()
        .iter()
        .filter_map(|unit| kind.admit(sample(kind, unit), None).ok())
        .collect();
    if costs.len() != kind.units().len() {
        return false;
    }
    let rule = kind.sum_rule().rule();
    costs.iter().all(|a| {
        costs.iter().all(|b| {
            let same = a.quantity().measure().unit == b.quantity().measure().unit;
            let sum = rule.sum(a.quantity(), b.quantity());
            match kind.sum_rule() {
                SumRuleName::ConvertInDimension => sum.is_ok(),
                SumRuleName::SameUnitOnly => sum.is_ok() == same,
            }
        })
    })
}

fn derivation_ok(kind: &CostKind, kinds: &CostKinds) -> bool {
    kind.may_derive_from()
        .iter()
        .all(|from| from != kind.name() && kinds.get(from).is_some())
}
