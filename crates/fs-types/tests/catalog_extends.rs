//! MS-4: the catalog file carries `extends` (`types.capnp` `@6`), only when there are parents.
//!
//! Pattern: Specification (round trip, byte identity with v0.1.9, edge parse, no resolving on read).
mod inherit_support;

use capnp::message::Builder;
use capnp::serialize;
use fs_kernel_types::types_capnp::type_catalog::describe_results;
use fs_kernel_types::{
    BasicType, CheckedName, FieldDescription, KindName, PublishedKinds, TypeDescription,
    TypeRegistry,
};

use inherit_support::*;

fn old_registry() -> TypeRegistry {
    let mut registry = TypeRegistry::new();
    registry
        .add(
            TypeDescription::new("Person", "fs-people", "RFC 9553 Card", "person")
                .field(
                    FieldDescription::new("name", BasicType::Name)
                        .required()
                        .label("person.name"),
                )
                .field(
                    FieldDescription::new("emails", BasicType::Email)
                        .multiple()
                        .label("person.emails"),
                ),
        )
        .expect("sound");
    registry
        .add(TypeDescription::new(
            "Place", "fs-maps", "RFC 5870", "place",
        ))
        .expect("sound");
    registry
}

fn with_parents() -> TypeRegistry {
    resolve(vec![
        sheet("Note", vec![f("title"), f("body")], &["Object"]),
        sheet("Memo", vec![f("due")], &["Note"]),
    ])
    .expect("resolves")
}

#[test]
fn a_registry_without_parents_is_byte_identical_to_v0_1_9() {
    let old = include_bytes!("fixtures/catalog_v0_1_9.bin");
    assert_eq!(old_registry().catalog_file(), old.to_vec());
    let back = TypeRegistry::from_catalog_file(old).expect("reads");
    assert!(back.iter().all(|d| d.parents().is_empty()));
    assert_eq!(back.catalog_file(), old.to_vec());
}

#[test]
fn parents_round_trip_with_field_order() {
    let written = with_parents();
    let back = TypeRegistry::from_catalog_file(&written.catalog_file()).expect("reads");
    assert_eq!(back.get("Note"), written.get("Note"));
    assert_eq!(back.get("Memo").unwrap().parents(), [kind("Note")]);
    assert_eq!(back.get("Note").unwrap().parents(), [KindName::object()]);
    assert_eq!(
        names(&back, "Memo"),
        ["id", "published", "updated", "title", "body", "due"]
    );
    assert_eq!(back.catalog_file(), written.catalog_file());
}

#[test]
fn a_file_with_parents_differs_from_one_without() {
    assert_ne!(with_parents().catalog_file(), old_registry().catalog_file());
}

#[test]
fn the_read_registry_is_a_published_source_of_resolved_parents() {
    let back = TypeRegistry::from_catalog_file(&with_parents().catalog_file()).expect("reads");
    let mut mine = TypeRegistry::new();
    mine.resolve(vec![sheet("Todo", vec![f("done")], &["Memo"])], &back)
        .expect("resolves against the read catalog");
    assert_eq!(
        names(&mine, "Todo"),
        ["id", "published", "updated", "title", "body", "due", "done"]
    );
    assert!(back.kind(&kind("Memo")).is_some());
}

fn file_with_parent(parent: &str) -> Vec<u8> {
    let mut message = Builder::new_default();
    let root = message.init_root::<describe_results::Builder<'_>>();
    let mut types = root.init_types(1);
    let mut one = types.reborrow().get(0);
    one.set_name("Note");
    one.set_program("fs-test");
    one.set_standard("Test");
    one.set_label("t");
    one.init_extends(1).set(0, parent);
    let mut out = Vec::new();
    serialize::write_message(&mut out, &message).expect("memory");
    out
}

#[test]
fn a_parent_name_that_is_no_kind_name_is_refused_at_the_edge() {
    for bad in ["has space", "", "1Note", "Note/x"] {
        let refused = TypeRegistry::from_catalog_file(&file_with_parent(bad));
        assert!(refused.is_err(), "{bad:?} must be refused");
    }
}

#[test]
fn the_reader_never_resolves_a_parent_that_is_not_there() {
    let back = TypeRegistry::from_catalog_file(&file_with_parent("Elsewhere")).expect("reads");
    let note = back.get("Note").expect("kept");
    assert_eq!(note.parents(), [kind("Elsewhere")]);
    assert!(note.fields.is_empty(), "no parent field was added on read");
    assert_eq!(KindName::parse("Elsewhere").unwrap().as_str(), "Elsewhere");
}
