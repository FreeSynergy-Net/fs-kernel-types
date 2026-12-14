//! Kind sheets: resolution of parents, cycles, unknown parents, the diamond.
//!
//! Pattern: Specification (tests of `TypeRegistry::resolve`).
mod inherit_support;

use fs_kernel_types::{
    BaseKinds, CheckedName, DescriptionProblem as P, FieldDescription, KindName, KindSheet,
    PublishedKinds, TypeDescription, TypeRegistry, Widening,
};

use inherit_support::*;

#[test]
fn a_kind_resolves_to_its_parents_fields_and_its_own_base_first() {
    let r = resolve(vec![root(), sheet("Event", vec![f("start")], &["Root"])]).unwrap();
    assert_eq!(names(&r, "Event"), ["id", "name", "start"]);
    assert_eq!(r.get("Event").unwrap().parents(), [kind("Root")]);
    assert_eq!(r.get("Root").unwrap().parents(), []);
    assert!(r.get("Event").unwrap().is_kind(&kind("Event")));
    assert!(!r.get("Event").unwrap().is_kind(&kind("Root")));
}

#[test]
fn the_order_does_not_depend_on_the_order_of_the_batch() {
    let a = resolve(vec![
        root(),
        sheet("B", vec![f("b")], &["Root"]),
        sheet("C", vec![f("c")], &["Root"]),
        sheet("D", vec![f("d")], &["B", "C"]),
    ])
    .unwrap();
    let b = resolve(vec![
        sheet("D", vec![f("d")], &["B", "C"]),
        sheet("C", vec![f("c")], &["Root"]),
        sheet("B", vec![f("b")], &["Root"]),
        root(),
    ])
    .unwrap();
    assert_eq!(names(&a, "D"), ["id", "name", "b", "c", "d"]);
    assert_eq!(names(&a, "D"), names(&b, "D"));
    assert_eq!(a.catalog_file().len(), b.catalog_file().len());
}

#[test]
fn the_listed_order_of_the_parents_counts() {
    let r = resolve(vec![
        root(),
        sheet("B", vec![f("b")], &["Root"]),
        sheet("C", vec![f("c")], &["Root"]),
        sheet("D", vec![], &["C", "B"]),
    ])
    .unwrap();
    assert_eq!(names(&r, "D"), ["id", "name", "c", "b"]);
}

#[test]
fn a_restated_field_stays_at_its_inherited_place() {
    let r = resolve(vec![
        root(),
        sheet("K", vec![f("extra"), f("name").required()], &["Root"]),
    ])
    .unwrap();
    assert_eq!(names(&r, "K"), ["id", "name", "extra"]);
    assert!(r.get("K").unwrap().find_field("name").unwrap().required);
}

#[test]
fn a_cycle_is_refused_with_its_path_and_nothing_is_admitted() {
    let mut r = TypeRegistry::new();
    let err = r
        .resolve(
            vec![
                root(),
                sheet("A", vec![], &["B"]),
                sheet("B", vec![], &["C"]),
                sheet("C", vec![], &["A"]),
            ],
            &BaseKinds,
        )
        .err();
    assert_eq!(
        err,
        Some(P::Cycle(vec![kind("A"), kind("B"), kind("C"), kind("A")]))
    );
    assert!(r.is_empty());
}

#[test]
fn a_kind_that_extends_itself_is_a_cycle() {
    assert_eq!(
        resolve(vec![sheet("A", vec![], &["A"])]).err(),
        Some(P::Cycle(vec![kind("A"), kind("A")]))
    );
}

#[test]
fn an_unknown_parent_is_refused() {
    assert_eq!(
        resolve(vec![sheet("A", vec![], &["Nobody"])]).err(),
        Some(P::UnknownParent {
            kind: kind("A"),
            parent: kind("Nobody")
        })
    );
}

#[test]
fn a_parent_named_twice_is_refused() {
    assert_eq!(
        resolve(vec![root(), sheet("A", vec![], &["Root", "Root"])]).err(),
        Some(P::Duplicate("A.extends.Root".into()))
    );
}

#[test]
fn a_kind_that_exists_is_refused_and_a_failed_batch_changes_nothing() {
    let mut r = resolve(vec![root()]).unwrap();
    assert_eq!(
        r.resolve(vec![root()], &BaseKinds).err(),
        Some(P::TypeExists("Root".into()))
    );
    let err = r
        .resolve(
            vec![
                sheet("Fine", vec![], &["Root"]),
                sheet("Bad", vec![], &["Nobody"]),
            ],
            &BaseKinds,
        )
        .err();
    assert!(matches!(err, Some(P::UnknownParent { .. })));
    assert_eq!(r.len(), 1, "all or nothing");
    r.resolve(vec![sheet("Later", vec![f("x")], &["Root"])], &BaseKinds)
        .unwrap();
    assert_eq!(
        names(&r, "Later"),
        ["id", "name", "x"],
        "a parent is found in the registry"
    );
}

struct Elsewhere(TypeRegistry);

impl PublishedKinds for Elsewhere {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        self.0.get(name.as_str())
    }
}

#[test]
fn a_parent_can_be_a_published_kind() {
    let published = Elsewhere(resolve(vec![root()]).unwrap());
    let mut r = TypeRegistry::new();
    r.resolve(vec![sheet("Mine", vec![f("x")], &["Root"])], &published)
        .unwrap();
    assert_eq!(names(&r, "Mine"), ["id", "name", "x"]);
    assert!(
        r.get("Root").is_none(),
        "a published parent is not copied into the registry"
    );
}

#[test]
fn identical_fields_of_two_parents_are_kept_once() {
    let r = resolve(vec![
        sheet("B", vec![f("x")], &[]),
        sheet("C", vec![f("x")], &[]),
        sheet("D", vec![], &["B", "C"]),
    ])
    .unwrap();
    assert_eq!(names(&r, "D"), ["x"]);
}

#[test]
fn parents_that_disagree_are_refused_unless_the_child_narrows_both() {
    let parents = || {
        vec![
            sheet("B", vec![f("x")], &[]),
            sheet("C", vec![f("x").required()], &[]),
        ]
    };
    let with = |own: Vec<FieldDescription>| {
        let mut b = parents();
        b.push(sheet("D", own, &["B", "C"]));
        resolve(b)
    };
    assert_eq!(
        with(vec![]).err(),
        Some(P::ParentsDisagree {
            kind: kind("D"),
            field: part("x"),
            first: kind("B"),
            second: kind("C")
        })
    );
    // A restatement that narrows only one of them is no settlement: read-only is fine for B, but C needs `required`.
    assert!(matches!(
        with(vec![f("x").read_only()]).err(),
        Some(P::NotNarrowing {
            widening: Widening::RequiredToOptional,
            ..
        })
    ));
    let r = with(vec![f("x").required().read_only()]).unwrap();
    assert!(r.get("D").unwrap().find_field("x").unwrap().required);
}

#[test]
fn a_sheet_is_checked_when_it_is_made() {
    assert!(KindSheet::new(TypeDescription::new("lower", "fs-test", "Test", "t")).is_err());
    assert!(KindSheet::new(TypeDescription::new("Fine", "", "Test", "t")).is_err());
}

#[test]
fn the_problems_have_codes_and_text() {
    let p = P::Cycle(vec![kind("A"), kind("B"), kind("A")]);
    assert_eq!(p.code(), "cycle");
    assert_eq!(p.to_string(), "cycle: A -> B -> A");
    assert_eq!(Widening::MoreChoices.code(), "more-choices");
}

#[test]
fn a_sheet_named_like_a_published_kind_is_refused() {
    let mut r = TypeRegistry::new();
    assert_eq!(
        r.resolve(vec![sheet("Object", vec![f("x")], &[])], &BaseKinds)
            .err(),
        Some(P::TypeExists("Object".into()))
    );
    let published = Elsewhere(resolve(vec![root()]).unwrap());
    assert_eq!(
        r.resolve(
            vec![sheet("Mine", vec![], &["Root"]), sheet("Root", vec![], &[])],
            &published
        )
        .err(),
        Some(P::TypeExists("Root".into())),
        "no published base can be shadowed for the others of the batch"
    );
    assert_eq!(r.len(), 0);
}

/// A published kind with a command kind this version does not know (as read leniently from a newer catalog).
struct Newer(TypeDescription);

impl PublishedKinds for Newer {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        (name.as_str() == self.0.name).then_some(&self.0)
    }
}

#[test]
fn a_failure_during_admission_rolls_the_registry_back() {
    let newer = Newer(
        TypeDescription::new("Newer", "fs-test", "Test", "t")
            .field(f("x"))
            .command(fs_kernel_types::CommandDescription::new(
                "grow",
                fs_kernel_types::CommandKind::Unknown,
                "t.grow",
            )),
    );
    let mut r = resolve(vec![root()]).unwrap();
    let before = r.catalog_file();
    // `First` is admitted into the working copy before `Second` fails the strict check.
    let err = r
        .resolve(
            vec![
                sheet("First", vec![f("a")], &["Root"]),
                sheet("Second", vec![], &["Newer"]),
            ],
            &newer,
        )
        .err();
    assert!(matches!(err, Some(P::UnknownCommandKind(_))), "{err:?}");
    assert_eq!(r.len(), 1, "unchanged");
    assert!(r.get("First").is_none());
    assert_eq!(r.catalog_file(), before);
}
