//! Cost kinds (LN-5 a), part 5: `CostKindRow::parse` - an entry as text becomes a `CostKind`, or a typed refusal.
//!
//! Pattern: Specification (parse, don't validate: every wrong field fails loud at load, never falls back to a default).

mod cost_support;

use cost_support::{kind_name, measure, money_dimension, points_dimension, time_dimension};
use fs_kernel_types::{
    CheckedName, CostKindName, CostKindRow, CostKinds, CostProblem, Dimensions, RowField,
    SumRuleName, TypeProblem,
};

fn dimensions() -> Dimensions {
    let mut all = Dimensions::new();
    for d in [time_dimension(), points_dimension(), money_dimension()] {
        all.insert(d).unwrap();
    }
    all
}

fn co2e() -> CostKindRow<'static> {
    CostKindRow {
        name: "cost.co2e",
        dimension: "time",
        units: &["ucum:h"],
        steps: &[],
        sum_rule: "same-unit-only",
        sensitivity: "normal",
        takes_factors: false,
        role_split: true,
        derive_from: &["cost.time"],
    }
}

#[test]
fn a_row_becomes_a_kind_with_every_field_read() {
    let kind = co2e().parse(&dimensions()).unwrap();
    assert_eq!(kind.name(), &kind_name("cost.co2e"));
    assert_eq!(kind.dimension().name().as_str(), "time");
    assert_eq!(kind.units(), &[cost_support::unit("ucum:h")]);
    assert_eq!(kind.sum_rule(), SumRuleName::SameUnitOnly);
    assert_eq!(kind.sensitivity().as_str(), "normal");
    assert_eq!(kind, kind.clone().without_factors(), "factors are off");
    assert!(
        kind.admit(
            measure("1", "ucum:h"),
            Some(cost_support::role("https://example.org/role/dev"))
        )
        .is_ok()
    );
    assert_eq!(kind.may_derive_from(), &[CostKindName::time()]);
    assert!(kind.steps().is_none());
}

#[test]
fn a_steps_column_becomes_the_entered_steps_and_is_enforced() {
    let row = CostKindRow {
        steps: &["1", "2", "3"],
        ..co2e()
    };
    let kind = row.parse(&dimensions()).unwrap();
    assert_eq!(kind.steps().map(|steps| steps.values().len()), Some(3));
    assert!(kind.admit(measure("3", "ucum:h"), None).is_ok());
    assert!(matches!(
        kind.admit(measure("4", "ucum:h"), None),
        Err(CostProblem::OffSteps { .. })
    ));
}

#[test]
fn no_units_in_a_row_means_every_unit_of_the_dimension() {
    let row = CostKindRow {
        units: &[],
        ..co2e()
    };
    let kind = row.parse(&dimensions()).unwrap();
    assert_eq!(kind.units().len(), 5);
}

fn field_error(row: &CostKindRow<'_>) -> (RowField, TypeProblem) {
    match row.parse(&dimensions()) {
        Err(CostProblem::Field { field, problem }) => (field, problem),
        other => panic!("expected a field problem, got {other:?}"),
    }
}

#[test]
fn every_wrong_field_fails_loud_naming_the_field() {
    let bad = |f: fn(&mut CostKindRow<'static>)| {
        let mut row = co2e();
        f(&mut row);
        field_error(&row).0
    };
    assert_eq!(bad(|r| r.name = "Cost.Co2e"), RowField::Name);
    assert_eq!(bad(|r| r.dimension = "Time"), RowField::Dimension);
    assert_eq!(
        bad(|r| r.units = &["ucum:h", "iso4217:eur"]),
        RowField::Unit
    );
    assert_eq!(bad(|r| r.steps = &["one"]), RowField::Steps);
    assert_eq!(bad(|r| r.sensitivity = "Pay!"), RowField::Sensitivity);
    assert_eq!(bad(|r| r.derive_from = &["cost..x"]), RowField::DeriveFrom);
}

#[test]
fn a_typo_in_the_sum_rule_is_refused_never_defaulted() {
    let row = CostKindRow {
        sum_rule: "convert-in-dimenson",
        ..co2e()
    };
    assert_eq!(
        field_error(&row),
        (RowField::SumRule, TypeProblem::NotInList)
    );
}

#[test]
fn an_unknown_dimension_is_refused_naming_it() {
    let row = CostKindRow {
        dimension: "mass",
        ..co2e()
    };
    let got = row.parse(&dimensions());
    assert!(
        matches!(&got, Err(CostProblem::UnknownDimension(d)) if d.as_str() == "mass"),
        "{got:?}"
    );
}

#[test]
fn a_unit_the_dimension_does_not_hold_is_refused() {
    let row = CostKindRow {
        units: &["ucum:kg"],
        ..co2e()
    };
    assert!(matches!(
        row.parse(&dimensions()),
        Err(CostProblem::UnitNotInDimension { .. })
    ));
}

#[test]
fn a_new_row_loads_into_a_registry_with_no_code_change() {
    let all = CostKinds::from_rows(&[co2e()], &dimensions());
    // `cost.co2e` derives from `cost.time`, which is not in this set: refused at load.
    assert!(matches!(all, Err(CostProblem::UnknownDerivation { .. })));
    let alone = CostKindRow {
        derive_from: &[],
        ..co2e()
    };
    let all = CostKinds::from_rows(&[alone], &dimensions()).unwrap();
    assert!(all.get(&kind_name("cost.co2e")).is_some());
}

#[test]
fn the_same_name_twice_in_the_rows_is_refused() {
    let alone = CostKindRow {
        derive_from: &[],
        ..co2e()
    };
    assert!(matches!(
        CostKinds::from_rows(&[alone.clone(), alone], &dimensions()),
        Err(CostProblem::DuplicateKind(_))
    ));
}

#[test]
fn a_kind_may_derive_from_a_kind_later_in_the_rows() {
    let time = CostKindRow {
        name: "cost.time",
        derive_from: &[],
        ..co2e()
    };
    let all = CostKinds::from_rows(&[co2e(), time], &dimensions()).unwrap();
    assert_eq!(all.iter().count(), 2);
}
