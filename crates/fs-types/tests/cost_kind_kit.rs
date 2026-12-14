//! The check of cost kinds (rows C1 to C6): green on a good registry, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each registry of cost kinds; pattern of `quantity_kit.rs`).
#![cfg(feature = "conformance")]

mod cost_support;

use cost_support::{
    kind_name, money_dimension, points_kind, sensitivity, time_dimension, time_kind, unit,
};
use fs_kernel_types::kit::cost_kind::{CostKindRule, run};
use fs_kernel_types::{CostKind, CostKinds, Dimensions, SumRuleName};

fn dimensions() -> Dimensions {
    let mut all = Dimensions::new();
    for d in [
        time_dimension(),
        cost_support::points_dimension(),
        money_dimension(),
    ] {
        all.insert(d).unwrap();
    }
    all
}

fn money_kind(sum: SumRuleName) -> CostKind {
    CostKind::new(
        kind_name("cost.money"),
        money_dimension(),
        vec![unit("iso4217:EUR"), unit("iso4217:USD")],
        sum,
        sensitivity("pay"),
    )
    .unwrap()
}

fn good() -> CostKinds {
    let mut all = CostKinds::new();
    all.insert(time_kind()).unwrap();
    all.insert(points_kind()).unwrap();
    all.insert(money_kind(SumRuleName::SameUnitOnly).deriving_from(vec![kind_name("cost.time")]))
        .unwrap();
    all
}

fn rules(kinds: &CostKinds, dims: &Dimensions) -> Vec<CostKindRule> {
    run(kinds, dims).into_iter().map(|f| f.rule).collect()
}

fn one(kind: CostKind) -> CostKinds {
    let mut all = CostKinds::new();
    all.insert(kind).unwrap();
    all
}

#[test]
fn a_good_registry_is_green() {
    assert_eq!(run(&good(), &dimensions()), vec![]);
    assert_eq!(run(&CostKinds::new(), &dimensions()), vec![]);
}

#[test]
fn c1_a_kind_whose_dimension_the_host_does_not_hold_goes_red() {
    let got = run(&one(time_kind()), &Dimensions::new());
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got.iter()
            .all(|f| f.kind == fs_kernel_types::CostKindName::time())
    );
    assert!(got.iter().any(|f| f.rule == CostKindRule::Dimension));
}

#[test]
fn c1_a_unit_the_hosts_entry_dropped_goes_red_in_c1_and_c2() {
    // The host's `time` no longer holds `d`; the kind (a stale copy) still allows it.
    let mut stale = Dimensions::new();
    stale
        .insert(
            fs_kernel_types::Dimension::new(
                time_dimension().name().clone(),
                time_dimension().scale(),
                time_dimension().rounding(),
                time_dimension()
                    .units()
                    .filter(|(u, _)| **u != unit("ucum:d"))
                    .map(|(u, f)| (u.clone(), f.clone()))
                    .collect(),
            )
            .unwrap(),
        )
        .unwrap();
    let got = rules(&one(time_kind()), &stale);
    assert!(got.contains(&CostKindRule::Dimension), "{got:?}");
    assert!(got.contains(&CostKindRule::Admits), "{got:?}");
}

#[test]
fn c1_a_host_factor_that_differs_from_the_kinds_goes_red() {
    let mut other = Dimensions::new();
    let wrong = time_dimension()
        .units()
        .map(|(u, f)| {
            let f = if *u == unit("ucum:h") {
                fs_kernel_types::UnitFactor::new(
                    f.property().clone(),
                    fs_kernel_types::Exact::from_decimal(&cost_support::dec("3601")),
                    fs_kernel_types::Exact::zero(),
                )
                .unwrap()
            } else {
                f.clone()
            };
            (u.clone(), f)
        })
        .collect();
    other
        .insert(
            fs_kernel_types::Dimension::new(
                time_dimension().name().clone(),
                time_dimension().scale(),
                time_dimension().rounding(),
                wrong,
            )
            .unwrap(),
        )
        .unwrap();
    assert!(rules(&one(time_kind()), &other).contains(&CostKindRule::Dimension));
}

#[test]
fn c2_a_scale_that_starts_above_one_does_not_make_a_good_kind_red() {
    // The sample of a kind with a scale is a value of that scale, not `1`.
    let kind = CostKind::new(
        kind_name("cost.size"),
        cost_support::points_dimension(),
        vec![unit("ucum:{point}")],
        SumRuleName::SameUnitOnly,
        sensitivity("normal"),
    )
    .unwrap()
    .with_scale(vec![cost_support::dec("2"), cost_support::dec("3")])
    .unwrap();
    assert_eq!(run(&one(kind), &dimensions()), vec![]);
}

#[test]
fn c5_convert_in_dimension_on_money_goes_red() {
    let got = rules(
        &one(money_kind(SumRuleName::ConvertInDimension)),
        &dimensions(),
    );
    assert_eq!(got, vec![CostKindRule::SumRule]);
}

#[test]
fn c5_same_unit_only_on_time_is_fine() {
    let kind = CostKind::new(
        kind_name("cost.stopwatch"),
        time_dimension(),
        vec![unit("ucum:h"), unit("ucum:min")],
        SumRuleName::SameUnitOnly,
        sensitivity("normal"),
    )
    .unwrap();
    assert_eq!(run(&one(kind), &dimensions()), vec![]);
}

#[test]
fn c6_a_derivation_from_a_kind_that_is_not_there_goes_red() {
    let kind = money_kind(SumRuleName::SameUnitOnly).deriving_from(vec![kind_name("cost.nothing")]);
    assert_eq!(
        rules(&one(kind), &dimensions()),
        vec![CostKindRule::Derivation]
    );
}

#[test]
fn c6_a_kind_that_derives_from_itself_goes_red() {
    let kind = money_kind(SumRuleName::SameUnitOnly).deriving_from(vec![kind_name("cost.money")]);
    assert_eq!(
        rules(&one(kind), &dimensions()),
        vec![CostKindRule::Derivation]
    );
}

#[test]
fn a_fault_names_the_kind_that_broke_the_row() {
    let mut all = good();
    let bad = CostKind::new(
        kind_name("cost.bad"),
        money_dimension(),
        vec![unit("iso4217:EUR")],
        SumRuleName::SameUnitOnly,
        sensitivity("pay"),
    )
    .unwrap()
    .deriving_from(vec![kind_name("cost.gone")]);
    all.insert(bad).unwrap();
    let got = run(&all, &dimensions());
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].kind, kind_name("cost.bad"));
}
