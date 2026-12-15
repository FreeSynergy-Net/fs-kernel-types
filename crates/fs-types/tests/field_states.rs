//! The three field states: the rules a reviewer checks, one test each, with the privacy cases.
//!
//! Pattern: Specification (tests of the rules of `FieldStates`).

mod field_states_support;

use field_states_support::{PermitLike, PersonLike, kinds, part};
use fs_kernel_types::{
    CheckedName, FieldState, FieldStateProblem, FieldStates, KindName, Resolved, StartState,
    TemplateRule,
};
use std::collections::{BTreeMap, BTreeSet};

fn template() -> Resolved<String> {
    Resolved::new(BTreeMap::from([
        (part("name"), "Shared Name".to_owned()),
        (part("phone"), "555-1".to_owned()),
    ]))
}

fn shown(s: &FieldStates<String>, t: Option<&Resolved<String>>, f: &str) -> Option<String> {
    s.resolve(t, &PersonLike).value(&part(f)).cloned()
}

#[test]
fn inherit_own_empty_resolve() {
    let t = template();
    let mut s = FieldStates::without_template();
    s.set(part("name"), FieldState::Inherit, Some(&t), &PersonLike)
        .unwrap();
    assert_eq!(shown(&s, Some(&t), "name").as_deref(), Some("Shared Name"));
    s.set(
        part("name"),
        FieldState::Own("Mine".into()),
        Some(&t),
        &PersonLike,
    )
    .unwrap();
    assert_eq!(shown(&s, Some(&t), "name").as_deref(), Some("Mine"));
    s.set(part("name"), FieldState::Empty, Some(&t), &PersonLike)
        .unwrap();
    assert_eq!(shown(&s, Some(&t), "name"), None);
}

/// Privacy: a reader holds `Resolved` only; it has values and nothing else.
#[test]
fn reader_view_has_values_only() {
    let t = template();
    let mut s = FieldStates::without_template();
    s.set(part("name"), FieldState::Inherit, Some(&t), &PersonLike)
        .unwrap();
    s.set(
        part("nick"),
        FieldState::Own("n".into()),
        Some(&t),
        &PersonLike,
    )
    .unwrap();
    let seen = s.resolve(Some(&t), &PersonLike);
    // The inherited and the own value look the same: same type, no mark, no template id anywhere.
    let all: Vec<_> = seen
        .values()
        .map(|(n, v)| (n.to_string(), v.clone()))
        .collect();
    assert_eq!(
        all,
        [
            ("name".into(), "Shared Name".into()),
            ("nick".into(), "n".into())
        ]
    );
    let text = format!("{seen:?}");
    assert!(
        !text.contains("Inherit") && !text.contains("Own") && !text.contains("emplate"),
        "{text}"
    );
}

/// Privacy: no template id and no owner can be reached from the object (it never holds one): the Debug text of the
/// owner's form holds the field names and values only.
#[test]
fn object_holds_no_template_and_no_owner() {
    let t = template();
    let mut s = FieldStates::without_template();
    s.set(part("name"), FieldState::Inherit, Some(&t), &PersonLike)
        .unwrap();
    let text = format!("{s:?}");
    assert_eq!(
        text,
        "FieldStates { own: {}, inherited: {PartName { name: \"name\" }} }"
    );
}

/// Privacy: a field added to the template later is Empty in an existing instance, by storage.
#[test]
fn late_field_is_empty() {
    let mut s = FieldStates::without_template();
    let early = Resolved::new(BTreeMap::from([(part("name"), "A".to_owned())]));
    s.set(part("name"), FieldState::Inherit, Some(&early), &PersonLike)
        .unwrap();
    let later = template(); // now also has `phone`
    assert_eq!(s.state(&part("phone")), FieldState::Empty);
    assert_eq!(shown(&s, Some(&later), "phone"), None);
    assert_eq!(
        shown(&s, Some(&later), "name").as_deref(),
        Some("Shared Name")
    );
    // No wildcard in the stored parts: an instance holding nothing inherits nothing.
    let fresh = FieldStates::<String>::without_template();
    assert!(fresh.inherited_names().is_empty() && fresh.own_values().is_empty());
    assert_eq!(fresh.resolve(Some(&later), &PersonLike).values().count(), 0);
}

#[test]
fn adopting_starts_sensitive_fields_empty() {
    let s = FieldStates::<String>::adopting(&[part("name"), part("phone")], &PersonLike);
    assert_eq!(s.state(&part("name")), FieldState::Inherit);
    assert_eq!(s.state(&part("phone")), FieldState::Empty);
    assert_eq!(PersonLike.start(&part("phone")), StartState::Empty);
    assert_eq!(shown(&s, Some(&template()), "phone"), None);
}

/// D13 (decided 14.12.): on delete the ordinary inherited fields are copied, the sensitive ones are Empty ...
#[test]
fn delete_template_sensitive_default_empty() {
    let t = template();
    let mut s = FieldStates::without_template();
    s.set(part("name"), FieldState::Inherit, Some(&t), &PersonLike)
        .unwrap();
    s.set(part("phone"), FieldState::Inherit, Some(&t), &PersonLike)
        .unwrap();
    assert_eq!(s.keepable(&PersonLike), [part("phone")]);
    let after = s.detached(&t, &PersonLike, &BTreeSet::new());
    assert_eq!(shown(&after, None, "name").as_deref(), Some("Shared Name"));
    assert_eq!(shown(&after, None, "phone"), None);
    assert!(after.inherited_names().is_empty());
    assert_eq!(
        after.state(&part("name")),
        FieldState::Own(&"Shared Name".to_owned())
    );
}

/// ... unless the owner ticked to keep it; a tick on an ordinary field changes nothing.
#[test]
fn delete_template_tick_keeps_sensitive() {
    let t = template();
    let mut s = FieldStates::without_template();
    s.set(part("phone"), FieldState::Inherit, Some(&t), &PersonLike)
        .unwrap();
    let after = s.detached(
        &t,
        &PersonLike,
        &BTreeSet::from([part("phone"), part("zzz")]),
    );
    assert_eq!(shown(&after, None, "phone").as_deref(), Some("555-1"));
    assert_eq!(after.state(&part("zzz")), FieldState::Empty);
}

#[test]
fn delete_template_leaves_own_and_empty_alone() {
    let t = template();
    let mut s = FieldStates::without_template();
    s.set(
        part("name"),
        FieldState::Own("Mine".into()),
        Some(&t),
        &PersonLike,
    )
    .unwrap();
    let after = s.detached(&t, &PersonLike, &BTreeSet::new());
    assert_eq!(after, s);
    assert_eq!(shown(&after, None, "phone"), None);
}

/// G1: a permit only narrows; refused on EVERY write; a refused write changes nothing.
#[test]
fn permit_narrowing_refused_on_write() {
    let t = Resolved::new(BTreeMap::from([(part("read"), 5u32)]));
    let mut s = FieldStates::without_template();
    s.set(part("read"), FieldState::Own(3), Some(&t), &PermitLike)
        .unwrap();
    let before = s.clone();
    let wider = s.set(part("read"), FieldState::Own(9), Some(&t), &PermitLike);
    assert_eq!(
        wider,
        Err(FieldStateProblem::WiderThanTemplate(part("read")))
    );
    assert_eq!(s, before);
    // Permit Empty allows nothing: with no template an own value is refused too.
    let mut lone = FieldStates::<u32>::without_template();
    assert!(
        lone.set(part("read"), FieldState::Own(1), None, &PermitLike)
            .is_err()
    );
    assert_eq!(lone, FieldStates::without_template());
}

/// A template that narrows later: an own value that is now wider is not shown and is reported.
#[test]
fn own_value_wider_than_narrowed_template_is_hidden_and_reported() {
    let wide = Resolved::new(BTreeMap::from([(part("read"), 5u32)]));
    let mut s = FieldStates::without_template();
    s.set(part("read"), FieldState::Own(4), Some(&wide), &PermitLike)
        .unwrap();
    let narrow = Resolved::new(BTreeMap::from([(part("read"), 2u32)]));
    assert_eq!(
        s.resolve(Some(&narrow), &PermitLike).value(&part("read")),
        None
    );
    assert_eq!(
        s.unfit(Some(&narrow), &PermitLike),
        [(
            part("read"),
            FieldStateProblem::WiderThanTemplate(part("read"))
        )]
    );
    assert_eq!(s.unfit(Some(&wide), &PermitLike), []);
}

#[test]
fn inherit_needs_a_template_value() {
    let mut s = FieldStates::<String>::without_template();
    assert_eq!(
        s.set(part("name"), FieldState::Inherit, None, &PersonLike),
        Err(FieldStateProblem::NoTemplate(part("name")))
    );
    assert_eq!(
        s.set(
            part("nope"),
            FieldState::Inherit,
            Some(&template()),
            &PersonLike
        ),
        Err(FieldStateProblem::NotInTemplate(part("nope")))
    );
    assert_eq!(s, FieldStates::without_template());
}

/// One level per call: a state with no template shows only its own values; the store passes the template's
/// resolved values (which it resolved from its own template) in.
#[test]
fn resolution_is_one_level() {
    let root = Resolved::new(BTreeMap::from([(part("name"), "Root".to_owned())]));
    let mut middle = FieldStates::without_template();
    middle
        .set(part("name"), FieldState::Inherit, Some(&root), &PersonLike)
        .unwrap();
    let mut leaf = FieldStates::without_template();
    let middle_seen = middle.resolve(Some(&root), &PersonLike);
    leaf.set(
        part("name"),
        FieldState::Inherit,
        Some(&middle_seen),
        &PersonLike,
    )
    .unwrap();
    assert_eq!(
        shown(&leaf, Some(&middle_seen), "name").as_deref(),
        Some("Root")
    );
    assert_eq!(shown(&leaf, None, "name"), None);
}

#[test]
fn restore_refuses_a_name_in_both_states() {
    let r = FieldStates::restore(
        BTreeMap::from([(part("name"), "x".to_owned())]),
        BTreeSet::from([part("name")]),
    );
    assert_eq!(r, Err(FieldStateProblem::InBothStates(part("name"))));
}

#[test]
fn template_kind_is_the_rules_decision() {
    let child = KindName::profile();
    let template = KindName::object();
    assert!(
        PersonLike
            .admits_template(&child, &template, &kinds())
            .is_ok()
    );
    let other = KindName::parse("Other").unwrap();
    assert!(
        PersonLike
            .admits_template(&child, &other, &kinds())
            .is_err()
    );
}
