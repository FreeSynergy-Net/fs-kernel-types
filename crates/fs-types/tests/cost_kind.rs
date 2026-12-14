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
use fs_kernel_types::{BasicValue, CostKind, CostProblem, Exact, Reference, RoleRef};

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

fn sensitivity(word: &str) -> SensitivityName {
    SensitivityName::parse(word).unwrap()
}

fn kind_name(word: &str) -> CostKindName {
    CostKindName::parse(word).unwrap()
}

/// Time, narrowed to hours and days (the dimension also holds s, min, wk).
fn time_kind() -> CostKind {
    CostKind::new(
        CostKindName::time(),
        time_dimension(),
        vec![cost_support::unit("ucum:h"), cost_support::unit("ucum:d")],
        SumRuleName::ConvertInDimension,
        sensitivity("normal"),
    )
    .unwrap()
}

/// Points on a Fibonacci scale, with roles.
fn points_kind() -> CostKind {
    CostKind::new(
        kind_name("cost.points"),
        cost_support::points_dimension(),
        vec![cost_support::unit("ucum:{point}")],
        SumRuleName::SameUnitOnly,
        sensitivity("normal"),
    )
    .unwrap()
    .with_scale(["1", "2", "3", "5", "8", "13"].map(dec).to_vec())
    .unwrap()
    .with_role_split()
}

fn role(iri: &str) -> RoleRef {
    RoleRef::new(Reference::parse(iri).unwrap())
}

#[test]
fn k13_a_unit_outside_the_kind_is_refused_even_when_the_dimension_holds_it() {
    let kind = time_kind();
    let cost = kind.admit(measure("2", "ucum:h"), None).unwrap();
    assert_eq!(cost.kind(), &CostKindName::time());
    assert_eq!(cost.quantity().measure(), &measure("2", "ucum:h"));
    // `min` is in the dimension `time` but not in this kind.
    assert_eq!(
        kind.admit(measure("30", "ucum:min"), None),
        Err(CostProblem::UnitNotAllowed {
            kind: CostKindName::time(),
            unit: cost_support::unit("ucum:min"),
        })
    );
    // A unit of another dimension too.
    assert!(matches!(
        kind.admit(measure("1", "iso4217:EUR"), None),
        Err(CostProblem::UnitNotAllowed { .. })
    ));
}

#[test]
fn a_kind_cannot_allow_a_unit_its_dimension_does_not_hold() {
    let built = CostKind::new(
        CostKindName::time(),
        time_dimension(),
        vec![cost_support::unit("ucum:h"), cost_support::unit("ucum:mo")],
        SumRuleName::ConvertInDimension,
        sensitivity("normal"),
    );
    assert!(
        matches!(built, Err(CostProblem::UnitNotInDimension { .. })),
        "{built:?}"
    );
    let empty = CostKind::new(
        CostKindName::time(),
        time_dimension(),
        vec![],
        SumRuleName::ConvertInDimension,
        sensitivity("normal"),
    );
    assert_eq!(empty, Err(CostProblem::NoUnits(CostKindName::time())));
}

#[test]
fn a_role_is_refused_where_the_kind_does_not_split_by_role() {
    let someone = role("https://example.org/roles/ux");
    assert_eq!(
        time_kind().admit(measure("2", "ucum:h"), Some(someone.clone())),
        Err(CostProblem::RoleNotAllowed(CostKindName::time()))
    );
    let cost = points_kind()
        .admit(measure("3", "ucum:{point}"), Some(someone.clone()))
        .unwrap();
    assert_eq!(cost.role(), Some(&someone));
    assert_eq!(
        time_kind()
            .admit(measure("2", "ucum:h"), None)
            .unwrap()
            .role(),
        None
    );
}

#[test]
fn k19_entered_points_must_sit_on_the_scale() {
    let kind = points_kind();
    assert!(kind.admit(measure("5", "ucum:{point}"), None).is_ok());
    // The same number written with another scale of digits is the same value.
    assert!(kind.admit(measure("5.0", "ucum:{point}"), None).is_ok());
    for off in ["4", "7.5", "0", "21"] {
        assert_eq!(
            kind.admit(measure(off, "ucum:{point}"), None),
            Err(CostProblem::OffScale {
                kind: kind_name("cost.points"),
                value: dec(off),
            }),
            "{off}"
        );
    }
}

#[test]
fn a_kind_without_a_scale_takes_any_value_and_an_empty_scale_is_refused() {
    assert!(time_kind().admit(measure("7.5", "ucum:h"), None).is_ok());
    let none = CostKind::new(
        kind_name("cost.points"),
        cost_support::points_dimension(),
        vec![cost_support::unit("ucum:{point}")],
        SumRuleName::SameUnitOnly,
        sensitivity("normal"),
    )
    .unwrap()
    .with_scale(vec![]);
    assert_eq!(
        none.err(),
        Some(CostProblem::EmptyScale(kind_name("cost.points")))
    );
}

#[test]
fn a_kind_reads_back_what_it_was_given() {
    let kind = points_kind();
    assert_eq!(kind.name(), &kind_name("cost.points"));
    assert_eq!(kind.sum_rule(), SumRuleName::SameUnitOnly);
    assert_eq!(kind.sensitivity(), &sensitivity("normal"));
    assert!(kind.takes_factors(), "factors are on by default (S4)");
    assert!(kind.role_split());
    assert!(!time_kind().role_split());
    let money = CostKind::new(
        kind_name("cost.money"),
        money_dimension(),
        vec![cost_support::unit("iso4217:EUR")],
        SumRuleName::SameUnitOnly,
        sensitivity("pay"),
    )
    .unwrap()
    .without_factors()
    .deriving_from(vec![CostKindName::time()]);
    assert!(!money.takes_factors());
    assert_eq!(money.may_derive_from(), &[CostKindName::time()]);
    assert_eq!(money.dimension().name().as_str(), "currency");
}

use fs_kernel_types::CostKinds;

fn registry() -> CostKinds {
    let mut all = CostKinds::new();
    all.insert(points_kind()).unwrap();
    all.insert(time_kind()).unwrap();
    all
}

#[test]
fn the_registry_answers_none_for_a_kind_it_does_not_know() {
    let all = registry();
    assert!(all.get(&kind_name("cost.co2e")).is_none());
    assert_eq!(all.get(&CostKindName::time()), Some(&time_kind()));
    assert!(CostKinds::new().get(&CostKindName::time()).is_none());
}

#[test]
fn a_second_kind_of_the_same_name_is_refused_and_replaces_nothing() {
    let mut all = registry();
    // Same name, other rules: it must not take the place of the first.
    let other = CostKind::new(
        CostKindName::time(),
        time_dimension(),
        vec![cost_support::unit("ucum:min")],
        SumRuleName::SameUnitOnly,
        sensitivity("pay"),
    )
    .unwrap();
    assert_eq!(
        all.insert(other),
        Err(CostProblem::DuplicateKind(CostKindName::time()))
    );
    assert_eq!(all.get(&CostKindName::time()), Some(&time_kind()));
}

#[test]
fn the_registry_lists_kinds_in_name_order() {
    let all = registry();
    let names: Vec<&str> = all.iter().map(|kind| kind.name().as_str()).collect();
    assert_eq!(names, ["cost.points", "cost.time"]);
}

#[test]
fn admit_by_name_goes_through_the_named_kind() {
    let all = registry();
    let cost = all
        .admit(&CostKindName::time(), measure("3", "ucum:h"), None)
        .unwrap();
    assert_eq!(cost.kind(), &CostKindName::time());
    // The rules of the named kind apply: points are on the scale, `4` is not.
    assert!(
        all.admit(
            &kind_name("cost.points"),
            measure("5", "ucum:{point}"),
            None
        )
        .is_ok()
    );
    assert!(matches!(
        all.admit(
            &kind_name("cost.points"),
            measure("4", "ucum:{point}"),
            None
        ),
        Err(CostProblem::OffScale { .. })
    ));
    // A time unit under the points kind is no points.
    assert!(matches!(
        all.admit(&kind_name("cost.points"), measure("3", "ucum:h"), None),
        Err(CostProblem::UnitNotAllowed { .. })
    ));
}

#[test]
fn admit_by_an_unknown_name_names_the_kind_it_missed() {
    assert_eq!(
        registry().admit(&kind_name("cost.co2e"), measure("1", "ucum:kg"), None),
        Err(CostProblem::UnknownKind(kind_name("cost.co2e")))
    );
}

#[test]
fn k21_the_time_slot_finds_its_kind_by_the_fixed_name() {
    // A host that ships no time kind gets a refusal, never a different kind in its place.
    let mut without_time = CostKinds::new();
    without_time.insert(points_kind()).unwrap();
    assert_eq!(
        without_time.admit(&CostKindName::time(), measure("1", "ucum:h"), None),
        Err(CostProblem::UnknownKind(CostKindName::time()))
    );
    assert!(registry().get(&CostKindName::time()).is_some());
}
