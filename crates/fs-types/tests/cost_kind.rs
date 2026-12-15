//! Cost kinds (LN-5 a), part 2: the kind with its `admit` (units narrower than the dimension, roles, the steps of entered values).

mod cost_support;

use cost_support::{
    dec, kind_name, measure, money_dimension, points_kind, role, sensitivity, time_dimension,
    time_kind,
};
use fs_kernel_types::{CheckedName, CostKind, CostKindName, CostProblem, SumRuleName};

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
fn k19_entered_points_must_sit_on_the_steps() {
    let kind = points_kind();
    assert!(kind.admit(measure("5", "ucum:{point}"), None).is_ok());
    // The same number written with another spelling of digits is the same value.
    assert!(kind.admit(measure("5.0", "ucum:{point}"), None).is_ok());
    for off in ["4", "7.5", "0", "21"] {
        assert_eq!(
            kind.admit(measure(off, "ucum:{point}"), None),
            Err(CostProblem::OffSteps {
                kind: kind_name("cost.points"),
                value: dec(off),
            }),
            "{off}"
        );
    }
}

#[test]
fn a_kind_without_steps_takes_any_value_and_empty_steps_are_refused() {
    assert!(time_kind().admit(measure("7.5", "ucum:h"), None).is_ok());
    let none = CostKind::new(
        kind_name("cost.points"),
        cost_support::points_dimension(),
        vec![cost_support::unit("ucum:{point}")],
        SumRuleName::SameUnitOnly,
        sensitivity("normal"),
    )
    .unwrap()
    .with_steps(vec![]);
    assert_eq!(
        none.err(),
        Some(CostProblem::EmptySteps(kind_name("cost.points")))
    );
}

#[test]
fn a_kind_reads_back_what_it_was_given() {
    let kind = points_kind();
    assert_eq!(kind.name(), &kind_name("cost.points"));
    assert_eq!(kind.sum_rule(), SumRuleName::SameUnitOnly);
    assert_eq!(kind.sensitivity(), &sensitivity("normal"));
    assert_ne!(
        kind,
        kind.clone().without_factors(),
        "factors are on by default (S4)"
    );
    let unit = || measure("1", "ucum:{point}");
    assert!(
        kind.admit(
            unit(),
            Some(cost_support::role("https://example.org/role/dev"))
        )
        .is_ok()
    );
    assert!(matches!(
        time_kind().admit(
            measure("1", "ucum:h"),
            Some(cost_support::role("https://example.org/role/dev"))
        ),
        Err(CostProblem::RoleNotAllowed(_))
    ));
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
    assert_eq!(money, money.clone().without_factors(), "factors are off");
    assert_eq!(money.may_derive_from(), &[CostKindName::time()]);
    assert_eq!(money.dimension().name().as_str(), "currency");
}

#[test]
fn entry_steps_admit_by_number_and_are_never_empty() {
    use fs_kernel_types::EntrySteps;
    assert!(EntrySteps::new(vec![]).is_none());
    let steps = EntrySteps::new(vec![dec("1"), dec("2.0")]).unwrap();
    assert_eq!(steps.values().len(), 2);
    assert!(steps.admits(&dec("2")));
    assert!(steps.admits(&dec("1.00")));
    assert!(!steps.admits(&dec("3")));
}
