//! Cost kinds (LN-5 a), part 3: the registry `CostKinds`.

mod cost_support;

use cost_support::{kind_name, measure, points_kind, sensitivity, time_dimension, time_kind};
use fs_kernel_types::{CheckedName, CostKind, CostKindName, CostKinds, CostProblem, SumRuleName};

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
