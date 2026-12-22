//! The base kinds `Collection`, `OrderedCollection` and `List`: what a kind that extends them gets.
//!
//! Pattern: Specification (tests of `BaseKinds`, `TypeRegistry::resolve` and the K9 resolution row over the collection kinds).
mod inherit_support;

use fs_kernel_types::kit::COLLECTION;
use fs_kernel_types::{BaseKinds, BasicType, KindName, PublishedKinds};

use inherit_support::*;

#[test]
fn collection_extends_object_and_has_an_optional_item_kind() {
    let c = BaseKinds.kind(&KindName::collection()).unwrap();
    c.validate().unwrap();
    assert_eq!(c.parents(), [KindName::object()]);
    assert_eq!(c.commands, vec![]);
    let o = BaseKinds.kind(&KindName::object()).unwrap();
    assert_eq!(c.fields[..o.fields.len()], o.fields[..]);
    let own = &c.fields[o.fields.len()..];
    assert_eq!(own.len(), COLLECTION.fields.len());
    assert_eq!(own[0].name.as_str(), "itemKind");
    assert_eq!(own[0].basic, BasicType::Text);
    assert!(!own[0].required && !own[0].read_only);
}

#[test]
fn ordered_collection_and_list_add_no_field() {
    let c = BaseKinds.kind(&KindName::collection()).unwrap();
    let oc = BaseKinds.kind(&KindName::ordered_collection()).unwrap();
    let l = BaseKinds.kind(&KindName::list()).unwrap();
    oc.validate().unwrap();
    l.validate().unwrap();
    assert_eq!(oc.parents(), [KindName::collection()]);
    assert_eq!(l.parents(), [KindName::ordered_collection()]);
    assert_eq!(oc.fields, c.fields);
    assert_eq!(l.fields, c.fields);
    assert!(BaseKinds.kind(&kind("list")).is_none());
}

#[test]
fn a_kind_extending_list_resolves_with_the_chain_first() {
    let r = resolve(vec![sheet("Playlist", vec![f("loop")], &["List"])]).unwrap();
    let got = names(&r, "Playlist");
    assert_eq!(got[..3], ["id", "published", "updated"]);
    assert!(got.contains(&"itemKind".to_owned()));
    assert_eq!(got.last().unwrap(), "loop");
}
