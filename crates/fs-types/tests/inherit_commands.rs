//! Kind sheets: inherited commands, rebinding, redefinition.
//!
//! Pattern: Specification (tests of the commands of `resolve`).
mod inherit_support;

use fs_kernel_types::{
    BasicType, CommandDescription, CommandKind, DescriptionProblem as P, FieldDescription,
};

use inherit_support::*;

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
