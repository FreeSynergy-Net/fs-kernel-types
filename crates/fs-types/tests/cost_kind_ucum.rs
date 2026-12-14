//! The shipped cost kinds against the real UCUM table (`UcumTable`): the kit is green, and the time sums are exact.
//!
//! Pattern: Specification (the conformance check of the shipped set, run with the real table, not an in-memory one).
#![cfg(all(feature = "ucum", feature = "conformance"))]

mod cost_support;

use cost_support::{measure, unit};
use fs_kernel_types::kit::cost_kind::run;
use fs_kernel_types::kit::currency::currency_dimension;
use fs_kernel_types::{
    CheckedName, CostKindName, CostKinds, Dimensions, Exact, UcumTable, cost_dimensions,
    shipped_cost_kinds,
};

fn host() -> Dimensions {
    let mut all = Dimensions::new();
    for d in cost_dimensions(&UcumTable).unwrap() {
        all.insert(d).unwrap();
    }
    // The host's `currency`: the full iso4217 list is its catalog's (UN-3); two codes stand in for it here.
    all.insert(currency_dimension(&["EUR", "USD"]).unwrap())
        .unwrap();
    all
}

fn shipped() -> (CostKinds, Dimensions) {
    let dims = host();
    (shipped_cost_kinds(&dims).unwrap(), dims)
}

#[test]
fn the_kit_is_green_on_the_shipped_set_with_the_real_table() {
    let (kinds, dims) = shipped();
    assert_eq!(kinds.iter().count(), 3);
    assert_eq!(run(&kinds, &dims), vec![]);
}

#[test]
fn the_real_table_names_time_as_the_property_of_every_shipped_time_unit() {
    let (kinds, _) = shipped();
    let time = kinds.get(&CostKindName::time()).unwrap();
    assert_eq!(time.units().len(), 5);
    for unit in time.units() {
        let factor = time.dimension().factor(unit).unwrap();
        assert_eq!(factor.property().as_str(), "time");
    }
}

#[test]
fn one_hour_and_thirty_minutes_are_one_and_a_half_hours_exactly() {
    let (kinds, _) = shipped();
    let cost = |v: &str, u: &str| {
        kinds
            .admit(&CostKindName::time(), measure(v, u), None)
            .unwrap()
    };
    let (hour, half) = (cost("1", "ucum:h"), cost("30", "ucum:min"));
    let rule = kinds.get(&CostKindName::time()).unwrap().sum_rule().rule();
    let sum = rule.sum(hour.quantity(), half.quantity()).unwrap();
    assert_eq!(sum.measure(), &measure("1.5", "ucum:h"));
}

#[test]
fn eight_hours_are_exactly_a_third_of_a_day_and_twenty_four_hours_one_day() {
    let (kinds, _) = shipped();
    let hours = |v: &str| {
        kinds
            .admit(&CostKindName::time(), measure(v, "ucum:h"), None)
            .unwrap()
    };
    let day = unit("ucum:d");
    assert_eq!(
        hours("8").quantity().exact_in(&day),
        Ok(Exact::ratio(1, 3).unwrap())
    );
    assert_eq!(hours("24").quantity().exact_in(&day), Ok(Exact::one()));
}

#[test]
fn a_month_is_not_shipped_because_it_is_not_an_exact_number_of_seconds() {
    let (kinds, _) = shipped();
    assert!(
        kinds
            .admit(&CostKindName::time(), measure("1", "ucum:mo"), None)
            .is_err()
    );
}
