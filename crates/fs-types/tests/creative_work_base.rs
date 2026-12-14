//! The base kind `CreativeWork`: what a kind that extends it gets.
//!
//! Pattern: Specification (tests of `BaseKinds` and `TypeRegistry::resolve` over the base kind).
mod inherit_support;

use fs_kernel_types::{
    BaseKinds, BasicType, CheckedName, DescriptionProblem as P, FieldDescription, KindName,
    PublishedKinds,
};

use inherit_support::*;

const OWN: [&str; 5] = [
    "name",
    "description",
    "datePublished",
    "inLanguage",
    "licence",
];

#[test]
fn the_base_extends_object_and_lists_object_first_then_its_own_editable_fields() {
    let base = BaseKinds.kind(&KindName::creative_work()).unwrap();
    base.validate().unwrap();
    assert_eq!(base.parents(), [KindName::object()]);
    assert_eq!(base.commands, vec![]);
    let all: Vec<&str> = base.fields.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(&all[..3], ["id", "published", "updated"]);
    assert_eq!(&all[3..], OWN);
    let flags: Vec<bool> = base.fields.iter().map(|x| x.read_only).collect();
    assert_eq!(flags, [true, true, true, false, false, false, false, false]);
    let types: Vec<BasicType> = base.fields[3..].iter().map(|x| x.basic).collect();
    assert_eq!(
        types,
        [
            BasicType::Text,
            BasicType::MultilineText,
            BasicType::Date,
            BasicType::Language,
            BasicType::Text
        ]
    );
    assert!(base.fields.iter().all(|x| x.label.contains('.')));
    assert!(base.is_kind(&KindName::creative_work()));
}

#[test]
fn the_base_answers_only_its_exact_spelling() {
    assert!(BaseKinds.kind(&kind("creativeWork")).is_none());
    assert_eq!(
        KindName::parse("CreativeWork").unwrap(),
        KindName::creative_work()
    );
}

#[test]
fn a_kind_that_extends_it_gets_object_then_creative_work_then_its_own() {
    let r = resolve(vec![sheet("Movie", vec![f("duration")], &["CreativeWork"])]).unwrap();
    let got = names(&r, "Movie");
    assert_eq!(got.len(), 9);
    assert_eq!(got[..3], ["id", "published", "updated"]);
    assert_eq!(got[3..8], OWN);
    assert_eq!(got[8], "duration");
    assert_eq!(
        r.get("Movie").unwrap().parents(),
        [KindName::creative_work()]
    );
    assert_eq!(r.get("Movie").unwrap().commands, vec![]);
}

#[test]
fn a_child_cannot_make_an_inherited_object_field_editable_through_it() {
    let r = resolve(vec![sheet("Movie", vec![f("id")], &["CreativeWork"])]);
    assert!(matches!(r, Err(P::NotNarrowing { .. })), "{r:?}");
}

#[test]
fn a_child_may_make_an_own_field_of_the_base_required() {
    let r = resolve(vec![sheet(
        "Movie",
        vec![f("name").required()],
        &["CreativeWork"],
    )]);
    assert!(r.is_ok(), "{r:?}");
}

/// A second parent such as the `ValueFlows` recipe kind: has `name` and `description`, also extends `Object`. With
/// `same` the two lines are exactly the base's lines; otherwise they carry their own labels.
fn other(same: bool) -> fs_kernel_types::KindSheet {
    let base = BaseKinds.kind(&KindName::creative_work()).unwrap();
    let line = |n: &str| {
        let mut x = base.fields.iter().find(|x| x.name == n).unwrap().clone();
        if !same {
            x.label = format!("vf.{n}");
        }
        x
    };
    sheet(
        "Other",
        vec![line("name"), line("description")],
        &["Object"],
    )
}

#[test]
fn two_parents_with_the_same_lines_agree_and_keep_the_shared_object_once() {
    let r = resolve(vec![
        other(true),
        sheet("Both", vec![f("steps")], &["CreativeWork", "Other"]),
    ])
    .unwrap();
    let got = names(&r, "Both");
    assert_eq!(got.iter().filter(|n| *n == "name").count(), 1);
    assert_eq!(got.iter().filter(|n| *n == "id").count(), 1);
    assert_eq!(got.last().unwrap(), "steps");
}

#[test]
fn two_parents_with_different_lines_are_refused_unless_the_child_settles_the_field() {
    let both = |own: Vec<FieldDescription>| {
        resolve(vec![
            other(false),
            sheet("Both", own, &["CreativeWork", "Other"]),
        ])
    };
    assert!(matches!(both(vec![]), Err(P::ParentsDisagree { .. })));
    let own = |n: &str| {
        let base = BaseKinds.kind(&KindName::creative_work()).unwrap();
        base.fields
            .iter()
            .find(|x| x.name == n)
            .unwrap()
            .clone()
            .label("recipe.own")
    };
    let settled = both(vec![own("name"), own("description")]).unwrap();
    assert_eq!(settled.get("Both").unwrap().parents().len(), 2);
}

#[cfg(feature = "conformance")]
/// A published set whose `CreativeWork` has a read-only field of its own.
struct Locked(fs_kernel_types::TypeDescription);
#[cfg(feature = "conformance")]
impl PublishedKinds for Locked {
    fn kind(&self, n: &KindName) -> Option<&fs_kernel_types::TypeDescription> {
        if *n == KindName::creative_work() {
            Some(&self.0)
        } else {
            BaseKinds.kind(n)
        }
    }
}

#[cfg(feature = "conformance")]
#[test]
fn the_conformance_row_is_green_and_can_go_red() {
    use fs_kernel_types::kit::inheritance::{InheritRule, run};
    assert_eq!(run(&BaseKinds), vec![]);
    let mut bad = BaseKinds.kind(&KindName::creative_work()).unwrap().clone();
    bad.fields.last_mut().unwrap().read_only = true;
    let faults = run(&Locked(bad));
    assert!(
        faults
            .iter()
            .any(|x| x.rule == InheritRule::CreativeWorkBase)
    );
}
