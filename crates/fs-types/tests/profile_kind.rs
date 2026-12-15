//! PT-2: the base kind `Profile`, the single-lineage rule as data, and `PersonProfileRef`.
//!
//! Pattern: Specification (the sorts extend `Profile` and resolve; a second parent is refused once, by data; the base kind
//! hands out no template and no owner; the marker travels in the catalog file).
mod inherit_support;

use fs_kernel_types::{
    BaseKinds, BasicValue, DescriptionProblem as P, KindName, Lineage, PersonProfileRef,
    PublishedKinds, Reference, TypeRegistry,
};

use inherit_support::*;

#[test]
fn the_base_kind_profile_is_published_beside_object() {
    let profile = BaseKinds.kind(&KindName::profile()).expect("published");
    assert_eq!(profile.name, "Profile");
    assert_eq!(profile.parents(), [KindName::object()]);
    assert_eq!(profile.lineage(), Lineage::Single);
    assert_eq!(profile.commands.len(), 0);
    assert!(profile.validate().is_ok());
    assert!(BaseKinds.kind(&KindName::object()).is_some());
    assert_eq!(BaseKinds.kind(&kind("Person")), None);
}

#[test]
fn the_base_kind_has_no_template_and_no_owner_field() {
    let profile = BaseKinds.kind(&KindName::profile()).expect("published");
    let object = BaseKinds.kind(&KindName::object()).expect("published");
    let own: Vec<&str> = profile.fields.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(own, ["id", "published", "updated"], "only what Object has");
    assert_eq!(profile.fields, object.fields);
    for name in own {
        for banned in ["template", "owner", "anchor", "describes"] {
            assert!(!name.to_lowercase().contains(banned), "{name}");
        }
    }
}

#[test]
fn the_sorts_extend_profile_and_resolve() {
    let r = resolve(vec![
        sheet("PersonProfile", vec![f("card")], &["Profile"]),
        sheet("PermitProfile", vec![f("commands")], &["Profile"]),
        sheet("SettingsProfile", vec![f("values")], &["Profile"]),
        sheet("TasksProfile", vec![f("lanes")], &["PersonProfile"]),
    ])
    .expect("resolves");
    assert_eq!(r.get("PersonProfile").unwrap().parents(), [kind("Profile")]);
    assert_eq!(
        names(&r, "TasksProfile"),
        ["id", "published", "updated", "card", "lanes"]
    );
    for sort in [
        "PersonProfile",
        "PermitProfile",
        "SettingsProfile",
        "TasksProfile",
    ] {
        assert_eq!(r.get(sort).unwrap().lineage(), Lineage::Single, "{sort}");
    }
}

#[test]
fn a_second_parent_below_profile_is_refused() {
    let refused = resolve(vec![
        sheet("Tagged", vec![f("tag")], &["Object"]),
        sheet("PersonProfile", vec![], &["Profile", "Tagged"]),
    ]);
    assert_eq!(
        refused.err(),
        Some(P::SecondParent {
            kind: kind("PersonProfile"),
            under: kind("Profile")
        })
    );
    // The order of the parents does not matter.
    let first = resolve(vec![
        sheet("Tagged", vec![f("tag")], &["Object"]),
        sheet("PersonProfile", vec![], &["Tagged", "Profile"]),
    ]);
    assert_eq!(first.err().map(|e| e.code()), Some("second-parent"));
}

#[test]
fn a_second_parent_below_a_sort_is_refused_too() {
    let refused = resolve(vec![
        sheet("PersonProfile", vec![], &["Profile"]),
        sheet("PermitProfile", vec![], &["Profile"]),
        sheet("Mixed", vec![], &["PersonProfile", "PermitProfile"]),
    ]);
    assert_eq!(
        refused.err(),
        Some(P::SecondParent {
            kind: kind("Mixed"),
            under: kind("PersonProfile")
        })
    );
    let grand = resolve(vec![
        sheet("PersonProfile", vec![], &["Profile"]),
        sheet("TasksProfile", vec![], &["PersonProfile"]),
        sheet("Tagged", vec![], &["Object"]),
        sheet("Odd", vec![], &["Tagged", "TasksProfile"]),
    ]);
    assert_eq!(grand.err().map(|e| e.code()), Some("second-parent"));
}

#[test]
fn a_refused_batch_leaves_the_registry_unchanged() {
    let mut r = TypeRegistry::new();
    let before = r.catalog_file();
    let batch = vec![
        sheet("Tagged", vec![], &["Object"]),
        sheet("PersonProfile", vec![], &["Profile", "Tagged"]),
    ];
    assert!(r.resolve(batch, &BaseKinds).is_err());
    assert_eq!(r.catalog_file(), before);
    assert!(r.get("Tagged").is_none());
}

#[test]
fn two_parents_outside_profile_still_resolve() {
    let r = resolve(vec![
        sheet("A", vec![f("a")], &["Object"]),
        sheet("B", vec![f("b")], &["Object"]),
        sheet("Both", vec![f("c")], &["A", "B"]),
    ])
    .expect("resolves");
    assert_eq!(r.get("Both").unwrap().lineage(), Lineage::Many);
}

#[test]
fn a_sheet_cannot_shadow_the_base_kind_profile() {
    let refused = resolve(vec![sheet("Profile", vec![], &["Object"])]);
    assert_eq!(refused.err(), Some(P::TypeExists("Profile".to_owned())));
}

#[test]
fn a_sheet_that_sets_the_marker_itself_takes_one_parent() {
    let marked = |parents: &[&str]| sheet("Sorted", vec![], parents).lineage(Lineage::Single);
    let two = resolve(vec![
        sheet("A", vec![], &["Object"]),
        marked(&["Object", "A"]),
    ]);
    assert_eq!(
        two.err(),
        Some(P::SecondParent {
            kind: kind("Sorted"),
            under: kind("Sorted")
        })
    );
    let one = resolve(vec![
        marked(&["Object"]),
        sheet("Below", vec![], &["Sorted"]),
    ])
    .expect("resolves");
    assert_eq!(one.get("Below").unwrap().lineage(), Lineage::Single);
}

#[test]
fn the_marker_travels_in_the_catalog_file() {
    let written = resolve(vec![
        sheet("PersonProfile", vec![f("card")], &["Profile"]),
        sheet("Plain", vec![], &["Object"]),
    ])
    .expect("resolves");
    let back = TypeRegistry::from_catalog_file(&written.catalog_file()).expect("reads");
    assert_eq!(
        back.get("PersonProfile").unwrap().lineage(),
        Lineage::Single
    );
    assert_eq!(back.get("Plain").unwrap().lineage(), Lineage::Many);
    assert_eq!(back.catalog_file(), written.catalog_file());
    // The read registry is a published source that carries the marker on to a new sheet.
    let mut mine = TypeRegistry::new();
    let refused = mine.resolve(
        vec![sheet("Tasks", vec![], &["PersonProfile", "Plain"])],
        &back,
    );
    assert_eq!(refused.err().map(|e| e.code()), Some("second-parent"));
}

#[test]
fn a_catalog_without_the_marker_reads_as_many() {
    let plain = resolve(vec![sheet("Plain", vec![f("x")], &["Object"])]).expect("resolves");
    let back = TypeRegistry::from_catalog_file(&plain.catalog_file()).expect("reads");
    assert_eq!(back.get("Plain").unwrap().lineage(), Lineage::Many);
}

#[test]
fn a_person_profile_ref_holds_the_iri_and_nothing_else() {
    let id = Reference::parse("urn:uuid:0190f0f0-0000-7000-8000-000000000001").unwrap();
    let r = PersonProfileRef::new(id.clone());
    assert_eq!(r.id(), &id);
    assert_eq!(r.clone(), r);
    let other = Reference::parse("urn:uuid:0190f0f0-0000-7000-8000-000000000002").unwrap();
    assert_ne!(r, PersonProfileRef::new(other));
}
