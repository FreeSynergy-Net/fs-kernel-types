//! Cost kinds (LN-5 a): the checked names, the sum rules, the kind with its `admit`, and the registry.

use fs_kernel_types::{CheckedName, CostKindName, SensitivityName, SumRuleName, TypeProblem};

const KIND_MAX: usize = 64;

#[test]
fn kind_name_keeps_a_good_name_as_written() {
    for text in ["cost.time", "cost.co2e", "cost.story-points", "a", "x9.y-1"] {
        let name = CostKindName::parse(text).unwrap();
        assert_eq!(name.as_str(), text);
        assert_eq!(name.to_string(), text);
    }
    assert_eq!(CostKindName::time().as_str(), "cost.time");
}

#[test]
fn kind_name_refuses_what_is_no_name() {
    assert_eq!(CostKindName::parse(""), Err(TypeProblem::Empty));
    assert_eq!(
        CostKindName::parse(&"a".repeat(KIND_MAX + 1)),
        Err(TypeProblem::TooLong)
    );
    assert!(CostKindName::parse(&"a".repeat(KIND_MAX)).is_ok());
    for text in [
        "Cost.Time",
        "cost..x",
        ".cost",
        "cost.",
        "1cost",
        "cost time",
        "cost_time",
        "-cost",
        "cost.-x",
        "cost.x-",
        "cost--x",
        "cost.é",
    ] {
        assert_eq!(
            CostKindName::parse(text),
            Err(TypeProblem::Character),
            "{text:?}"
        );
    }
}

#[test]
fn sensitivity_name_is_one_lower_case_word_without_dots() {
    for text in ["normal", "pay", "a1-b"] {
        assert_eq!(SensitivityName::parse(text).unwrap().as_str(), text);
    }
    assert_eq!(SensitivityName::parse(""), Err(TypeProblem::Empty));
    assert_eq!(
        SensitivityName::parse(&"a".repeat(KIND_MAX + 1)),
        Err(TypeProblem::TooLong)
    );
    for text in ["Pay", "pay.x", "pay-", "-pay", "pay--x", "1pay", "pay x"] {
        assert_eq!(
            SensitivityName::parse(text),
            Err(TypeProblem::Character),
            "{text:?}"
        );
    }
}

#[test]
fn sum_rule_name_round_trips_and_refuses_an_unknown_word() {
    for rule in [SumRuleName::ConvertInDimension, SumRuleName::SameUnitOnly] {
        assert_eq!(SumRuleName::parse(rule.word()), Ok(rule));
        assert_eq!(rule.to_string(), rule.word());
    }
    assert_eq!(
        SumRuleName::ConvertInDimension.word(),
        "convert-in-dimension"
    );
    assert_eq!(SumRuleName::SameUnitOnly.word(), "same-unit-only");
    for text in ["", "Same-Unit-Only", "convert", "same-unit-only "] {
        assert_eq!(
            SumRuleName::parse(text),
            Err(TypeProblem::NotInList),
            "{text:?}"
        );
    }
}

mod cost_support;

use cost_support::{dec, measure, money_dimension, quantity, time_dimension};
use fs_kernel_types::{CostProblem, Exact};

fn exact(text: &str) -> Exact {
    Exact::from_decimal(&dec(text))
}

#[test]
fn convert_in_dimension_adds_across_units_exactly() {
    let time = time_dimension();
    let total = SumRuleName::ConvertInDimension
        .rule()
        .sum(
            &quantity(&time, "1", "ucum:h"),
            &quantity(&time, "30", "ucum:min"),
        )
        .unwrap();
    // In the unit of the first, exactly: 1 h + 30 min = 1.5 h.
    assert_eq!(total.measure().unit, cost_support::unit("ucum:h"));
    assert_eq!(total.base(), exact("5400"));
    assert_eq!(total.measure().value.normalized(), dec("1.5").normalized());
}

#[test]
fn same_unit_only_refuses_a_second_unit_even_inside_one_dimension() {
    let time = time_dimension();
    let refused = SumRuleName::SameUnitOnly.rule().sum(
        &quantity(&time, "1", "ucum:h"),
        &quantity(&time, "30", "ucum:min"),
    );
    assert_eq!(
        refused,
        Err(CostProblem::UnitsDiffer {
            left: cost_support::unit("ucum:h"),
            right: cost_support::unit("ucum:min"),
        })
    );
    let same = SumRuleName::SameUnitOnly
        .rule()
        .sum(
            &quantity(&time, "1", "ucum:h"),
            &quantity(&time, "2", "ucum:h"),
        )
        .unwrap();
    assert_eq!(same.base(), exact("10800"));
}

#[test]
fn no_rule_adds_one_currency_to_another() {
    let money = money_dimension();
    for rule in [SumRuleName::SameUnitOnly, SumRuleName::ConvertInDimension] {
        let refused = rule.rule().sum(
            &quantity(&money, "1", "iso4217:EUR"),
            &quantity(&money, "1", "iso4217:USD"),
        );
        assert!(refused.is_err(), "{rule}: EUR + USD must be refused");
    }
    let ok = SumRuleName::SameUnitOnly
        .rule()
        .sum(
            &quantity(&money, "100", "iso4217:EUR"),
            &quantity(&money, "50", "iso4217:EUR"),
        )
        .unwrap();
    assert_eq!(ok.measure(), &measure("150", "iso4217:EUR"));
}

#[test]
fn a_sum_across_two_dimensions_is_refused() {
    let time = time_dimension();
    let money = money_dimension();
    let refused = SumRuleName::ConvertInDimension.rule().sum(
        &quantity(&time, "1", "ucum:h"),
        &quantity(&money, "1", "iso4217:EUR"),
    );
    assert!(
        matches!(refused, Err(CostProblem::Quantity(_))),
        "{refused:?}"
    );
}
