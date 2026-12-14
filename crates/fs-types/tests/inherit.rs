//! Kind sheets: resolution of parents, one test per rule, with the cases that must be refused.
//!
//! Pattern: Specification (tests of `TypeRegistry::resolve`, `FieldDescription::narrows`).

use fs_types::{
    BaseKinds, BasicType, CheckedName, CommandDescription, CommandKind, DescriptionProblem as P,
    FieldDescription, KindName, KindSheet, PartName, PublishedKinds, TypeDescription, TypeRegistry,
    Widening,
};

fn kind(n: &str) -> KindName {
    KindName::parse(n).unwrap()
}

fn part(n: &str) -> PartName {
    PartName::parse(n).unwrap()
}

fn f(name: &str) -> FieldDescription {
    FieldDescription::new(name, BasicType::Text).label(&format!("t.{name}"))
}

fn sheet(name: &str, fields: Vec<FieldDescription>, parents: &[&str]) -> KindSheet {
    sheet_with(name, fields, vec![], parents)
}

fn sheet_with(
    name: &str,
    fields: Vec<FieldDescription>,
    commands: Vec<CommandDescription>,
    parents: &[&str],
) -> KindSheet {
    let mut d = TypeDescription::new(name, "fs-test", "Test", "t");
    for x in fields {
        d = d.field(x);
    }
    for c in commands {
        d = d.command(c);
    }
    let mut s = KindSheet::new(d).unwrap();
    for p in parents {
        s = s.extends(kind(p));
    }
    s
}

fn resolve(sheets: Vec<KindSheet>) -> Result<TypeRegistry, P> {
    let mut r = TypeRegistry::new();
    r.resolve(sheets, &BaseKinds)?;
    Ok(r)
}

fn names(r: &TypeRegistry, kind: &str) -> Vec<String> {
    r.get(kind)
        .unwrap()
        .fields
        .iter()
        .map(|x| x.name.clone())
        .collect()
}

fn root() -> KindSheet {
    sheet("Root", vec![f("id").required().read_only(), f("name")], &[])
}

#[test]
fn a_kind_resolves_to_its_parents_fields_and_its_own_base_first() {
    let r = resolve(vec![root(), sheet("Event", vec![f("start")], &["Root"])]).unwrap();
    assert_eq!(names(&r, "Event"), ["id", "name", "start"]);
    assert_eq!(r.get("Event").unwrap().parents(), [kind("Root")]);
    assert!(r.get("Root").unwrap().parents().is_empty());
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
    use fs_types::{AllowedMarks, Targets, ValueKindName};
    let mark = |n: &str| fs_types::contract_name::MarkName::parse(n).unwrap();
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

fn find_on(kind_name: &str) -> CommandDescription {
    CommandDescription::standard_find("t.find", kind_name)
}

fn touch(kind_name: &str) -> CommandDescription {
    CommandDescription::new("touch", CommandKind::Create, "t.touch").input(
        FieldDescription::new("item", BasicType::Reference)
            .label("t.item")
            .target(kind_name),
    )
}

#[test]
fn inherited_commands_are_rebound_in_input_and_result() {
    let r = resolve(vec![
        sheet_with("Root", vec![], vec![find_on("Root"), touch("Root")], &[]),
        sheet("Child", vec![], &["Root"]),
        sheet("Grand", vec![], &["Child"]),
    ])
    .unwrap();
    for k in ["Child", "Grand"] {
        let d = r.get(k).unwrap();
        assert_eq!(
            d.find_command("find").unwrap().result[0].target,
            k,
            "result of {k}"
        );
        assert_eq!(
            d.find_command("touch").unwrap().input[0].target,
            k,
            "input of {k}"
        );
        assert!(d.record_commands().iter().any(|c| c.name == "touch"));
    }
    assert_eq!(
        r.get("Root").unwrap().find_command("find").unwrap().result[0].target,
        "Root"
    );
}

#[test]
fn a_reference_to_another_kind_is_not_rebound() {
    let other = CommandDescription::new("link", CommandKind::Create, "t.link").input(
        FieldDescription::new("to", BasicType::Reference)
            .label("t.to")
            .target("Other"),
    );
    let r = resolve(vec![
        sheet_with("Root", vec![], vec![other], &[]),
        sheet("Child", vec![], &["Root"]),
    ])
    .unwrap();
    assert_eq!(
        r.get("Child").unwrap().find_command("link").unwrap().input[0].target,
        "Other"
    );
}

#[test]
fn a_child_redefining_an_inherited_command_is_refused() {
    let err = resolve(vec![
        sheet_with("Root", vec![], vec![touch("Root")], &[]),
        sheet_with("Child", vec![], vec![touch("Child")], &["Root"]),
    ])
    .err();
    assert_eq!(
        err,
        Some(P::CommandRedefined {
            kind: kind("Child"),
            command: part("touch")
        })
    );
}

#[test]
fn a_child_may_add_commands_of_its_own_after_the_inherited_ones() {
    let extra = CommandDescription::new("archive", CommandKind::Create, "t.archive");
    let r = resolve(vec![
        sheet_with("Root", vec![], vec![touch("Root")], &[]),
        sheet_with("Child", vec![], vec![extra], &["Root"]),
    ])
    .unwrap();
    let c: Vec<_> = r
        .get("Child")
        .unwrap()
        .commands
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(c, ["touch", "archive"]);
}

#[test]
fn two_parents_with_the_same_command_after_rebinding_give_it_once() {
    let r = resolve(vec![
        sheet_with("B", vec![], vec![touch("B")], &[]),
        sheet_with("C", vec![], vec![touch("C")], &[]),
        sheet("D", vec![], &["B", "C"]),
    ])
    .unwrap();
    assert_eq!(r.get("D").unwrap().commands.len(), 1);
    assert_eq!(r.get("D").unwrap().commands[0].input[0].target, "D");
}

#[test]
fn two_parents_with_different_commands_of_one_name_are_refused() {
    let other = CommandDescription::new("touch", CommandKind::Delete, "t.touch");
    let err = resolve(vec![
        sheet_with("B", vec![], vec![touch("B")], &[]),
        sheet_with("C", vec![], vec![other], &[]),
        sheet("D", vec![], &["B", "C"]),
    ])
    .err();
    assert_eq!(
        err,
        Some(P::CommandsDisagree {
            kind: kind("D"),
            command: part("touch"),
            first: kind("B"),
            second: kind("C")
        })
    );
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
