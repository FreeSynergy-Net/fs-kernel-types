//! The base kind `Object`: what a kind that extends it gets.
//!
//! Pattern: Specification (tests of `BaseKinds` and `TypeRegistry::resolve` over the base kind).
mod inherit_support;

use fs_kernel_types::{
    BaseKinds, CheckedName, DescriptionProblem as P, KindName, PublishedKinds, TypeDescription,
    TypeRegistry,
};

use inherit_support::*;

#[test]
fn a_kind_with_only_extends_object_gets_the_three_fields_first_and_read_only() {
    let r = resolve(vec![sheet(
        "Note",
        vec![f("title"), f("body")],
        &["Object"],
    )])
    .unwrap();
    assert_eq!(
        names(&r, "Note"),
        ["id", "published", "updated", "title", "body"]
    );
    let d = r.get("Note").unwrap();
    let flags: Vec<bool> = d.fields.iter().map(|x| x.read_only).collect();
    assert_eq!(flags, [true, true, true, false, false]);
    assert!(d.fields[0].required);
    assert_eq!(d.parents(), [KindName::object()]);
}

#[test]
fn the_base_has_labels_and_types_and_passes_validate() {
    let base = BaseKinds.kind(&KindName::object()).unwrap();
    base.validate().unwrap();
    assert!(base.is_kind(&KindName::object()));
    let labels: Vec<&str> = base.fields.iter().map(|x| x.label.as_str()).collect();
    assert_eq!(labels, ["object.id", "object.published", "object.updated"]);
    assert_eq!(base.commands, vec![]);
    assert_eq!(base.parents(), []);
}

#[test]
fn the_base_answers_only_object() {
    assert!(BaseKinds.kind(&kind("Person")).is_none());
    assert!(BaseKinds.kind(&kind("object")).is_none());
}

#[test]
fn lowercase_object_is_refused_as_a_type_name() {
    let d = TypeDescription::new("object", "fs-test", "Test", "t");
    assert_eq!(d.validate(), Err(P::BadName("object".to_owned())));
}

#[test]
fn lowercase_object_is_not_a_parent() {
    let r = resolve(vec![sheet("Note", vec![], &["object"])]);
    assert!(matches!(r, Err(P::UnknownParent { .. })));
}

#[test]
fn no_command_is_inherited_not_even_find() {
    let r = resolve(vec![sheet("Note", vec![f("title")], &["Object"])]).unwrap();
    assert_eq!(r.get("Note").unwrap().commands, vec![]);
}

#[test]
fn a_child_cannot_make_an_inherited_field_editable() {
    let editable = f("id");
    let r = resolve(vec![sheet("Note", vec![editable], &["Object"])]);
    assert!(matches!(r, Err(P::NotNarrowing { .. })), "{r:?}");
}

#[test]
fn the_order_is_the_same_on_every_run() {
    let a = resolve(vec![sheet("Note", vec![f("x"), f("y")], &["Object"])]).unwrap();
    let b = resolve(vec![sheet("Note", vec![f("x"), f("y")], &["Object"])]).unwrap();
    assert_eq!(names(&a, "Note"), names(&b, "Note"));
}

#[test]
fn a_registry_that_resolved_a_child_still_answers_through_the_base() {
    let mut r = TypeRegistry::new();
    r.resolve(vec![sheet("Note", vec![], &["Object"])], &BaseKinds)
        .unwrap();
    assert!(r.get("Note").is_some() && r.kind(&kind("Object")).is_none());
    assert_eq!(KindName::parse("Object").unwrap(), KindName::object());
}

#[cfg(feature = "conformance")]
/// A published set whose `Object` has an editable field.
struct Editable(TypeDescription);
impl PublishedKinds for Editable {
    fn kind(&self, n: &KindName) -> Option<&TypeDescription> {
        (n.as_str() == "Object").then_some(&self.0)
    }
}

#[cfg(feature = "conformance")]
#[test]
fn the_conformance_row_is_green_and_can_go_red() {
    use fs_kernel_types::kit::inheritance::{InheritRule, run};
    assert_eq!(run(&BaseKinds), vec![]);
    let bad = TypeDescription::new("Object", "fs-test", "Test", "object").field(f("id"));
    let faults = run(&Editable(bad));
    assert!(faults.iter().any(|x| x.rule == InheritRule::ObjectBase));
}
