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
