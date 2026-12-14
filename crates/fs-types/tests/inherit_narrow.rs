//! Kind sheets: the narrowing rule of a restated field.
//!
//! Pattern: Specification (tests of `FieldDescription::narrows` and its use in `resolve`).
mod inherit_support;

use fs_kernel_types::{
    BasicType, CheckedName, DescriptionProblem as P, FieldDescription, Widening,
};

use inherit_support::*;

#[test]
fn every_widening_is_refused_with_its_name_and_every_narrowing_admitted() {
    let choice = |k: &[&str]| {
        FieldDescription::new("x", BasicType::Choice)
            .label("t.x")
            .choices(k)
    };
    let reference = |t: &str| {
        FieldDescription::new("x", BasicType::Reference)
            .label("t.x")
            .target(t)
    };
    let any_ref = FieldDescription::new("x", BasicType::Reference).label("t.x");
    let rows: Vec<(FieldDescription, FieldDescription, Result<(), Widening>)> = vec![
        (
            f("x"),
            FieldDescription::new("x", BasicType::Name).label("t.x"),
            Err(Widening::Basic),
        ),
        (f("x"), f("x").multiple(), Err(Widening::Multiple)),
        (f("x").multiple(), f("x"), Err(Widening::Multiple)),
        (
            f("x").read_only(),
            f("x"),
            Err(Widening::ReadOnlyToEditable),
        ),
        (f("x").required(), f("x"), Err(Widening::RequiredToOptional)),
        (
            choice(&["a", "b"]),
            choice(&["a", "c"]),
            Err(Widening::MoreChoices),
        ),
        (
            reference("Person"),
            reference("Task"),
            Err(Widening::WiderTarget),
        ),
        (
            reference("Person"),
            any_ref.clone(),
            Err(Widening::WiderTarget),
        ),
        (f("x"), f("x").required(), Ok(())),
        (f("x"), f("x").read_only(), Ok(())),
        (f("x"), f("x").label("t.other"), Ok(())),
        (choice(&["a", "b"]), choice(&["b"]), Ok(())),
        (any_ref, reference("Person"), Ok(())),
        (f("x"), f("x"), Ok(())),
    ];
    for (inherited, child, expected) in rows {
        assert_eq!(
            child.narrows(&inherited),
            expected,
            "{inherited:?} -> {child:?}"
        );
        let r = resolve(vec![
            sheet("B", vec![inherited], &[]),
            sheet("C", vec![child], &["B"]),
        ]);
        match expected {
            Ok(()) => assert!(r.is_ok()),
            Err(widening) => assert_eq!(
                r.err(),
                Some(P::NotNarrowing {
                    kind: kind("C"),
                    field: part("x"),
                    widening
                })
            ),
        }
    }
}

#[test]
fn marks_and_mention_targets_may_only_shrink() {
    use fs_kernel_types::{AllowedMarks, Targets, ValueKindName};
    let mark = |n: &str| fs_kernel_types::contract_name::MarkName::parse(n).unwrap();
    let inline = |m: &[&str]| {
        FieldDescription::new("x", BasicType::InlineText)
            .label("t.x")
            .marks(AllowedMarks::of(m.iter().map(|n| mark(n))))
    };
    assert_eq!(
        inline(&["bold", "link"]).narrows(&inline(&["bold"])),
        Err(Widening::MoreMarks)
    );
    assert_eq!(
        inline(&["bold"]).narrows(&inline(&["bold", "link"])),
        Ok(())
    );
    let person = ValueKindName::whole(&kind("Person")).unwrap();
    let task = ValueKindName::whole(&kind("Task")).unwrap();
    let with = |t: &[&ValueKindName]| {
        inline(&[]).targets(Targets::of(t.iter().map(|k| (*k).clone())).unwrap())
    };
    assert_eq!(
        with(&[&person, &task]).narrows(&with(&[&person])),
        Err(Widening::MoreTargets)
    );
    assert_eq!(with(&[&person]).narrows(&with(&[&person, &task])), Ok(()));
}
