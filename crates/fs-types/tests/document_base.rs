//! The base kinds `Document` and `Page`: what a kind that extends them gets.
//!
//! Pattern: Specification (tests of `BaseKinds`, `TypeRegistry::resolve` and the field check over the base kinds).
mod inherit_support;

use std::collections::BTreeMap;

use fs_kernel_types::{BaseKinds, BasicRules, BasicType, KindName, PublishedKinds, RecordProblem};

use inherit_support::*;

fn record(pairs: &[(&str, &str)]) -> BTreeMap<String, Vec<String>> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), vec![(*v).to_owned()]))
        .collect()
}

#[test]
fn document_extends_creative_work_and_adds_content_and_a_required_media_type() {
    let d = BaseKinds.kind(&KindName::document()).unwrap();
    d.validate().unwrap();
    assert_eq!(d.parents(), [KindName::creative_work()]);
    assert_eq!(d.commands, vec![]);
    let cw = BaseKinds.kind(&KindName::creative_work()).unwrap();
    assert_eq!(d.fields[..cw.fields.len()], cw.fields[..]);
    let own = &d.fields[cw.fields.len()..];
    let got: Vec<(&str, BasicType, bool)> = own
        .iter()
        .map(|x| (x.name.as_str(), x.basic, x.required))
        .collect();
    assert_eq!(
        got,
        [
            ("content", BasicType::MultilineText, false),
            ("mediaType", BasicType::Choice, true)
        ]
    );
    assert_eq!(own[1].choices, ["markdown", "plain"]);
    assert!(own.iter().all(|x| !x.read_only));
}

#[test]
fn page_extends_document_with_no_field_of_its_own() {
    let p = BaseKinds.kind(&KindName::page()).unwrap();
    p.validate().unwrap();
    assert_eq!(p.parents(), [KindName::document()]);
    let d = BaseKinds.kind(&KindName::document()).unwrap();
    assert_eq!(p.fields, d.fields);
    assert!(BaseKinds.kind(&kind("page")).is_none());
}

#[test]
fn a_kind_extending_page_resolves_with_the_whole_chain_first() {
    let r = resolve(vec![sheet("Wiki", vec![f("backlinks")], &["Page"])]).unwrap();
    let got = names(&r, "Wiki");
    assert_eq!(got.len(), 11);
    assert_eq!(got[..3], ["id", "published", "updated"]);
    assert!(got.contains(&"content".to_owned()) && got.contains(&"mediaType".to_owned()));
    assert_eq!(got.last().unwrap(), "backlinks");
}

#[test]
fn a_page_record_without_media_type_or_with_an_unknown_one_is_refused() {
    let page = BaseKinds.kind(&KindName::page()).unwrap();
    let rules = BasicRules::standard();
    let ok = page.check_record(
        &rules,
        &record(&[("mediaType", "markdown"), ("content", "# Hi")]),
    );
    assert_eq!(ok, vec![]);
    let missing = page.check_record(&rules, &record(&[("content", "# Hi")]));
    assert!(
        missing
            .iter()
            .any(|i| i.field == "mediaType" && i.problem == RecordProblem::Missing)
    );
    let unknown = page.check_record(&rules, &record(&[("mediaType", "application/x-evil")]));
    assert!(
        unknown
            .iter()
            .any(|i| i.field == "mediaType" && matches!(i.problem, RecordProblem::Value(_)))
    );
}

#[test]
fn a_child_cannot_make_an_inherited_content_field_a_different_type() {
    let r = resolve(vec![sheet("Memo", vec![f("content")], &["Document"])]);
    assert!(r.is_err(), "{r:?}");
}

#[cfg(feature = "conformance")]
#[test]
fn the_conformance_row_goes_red_for_a_document_that_drops_a_parent_field() {
    use fs_kernel_types::kit::inheritance::{InheritRule, run};
    struct Broken(fs_kernel_types::TypeDescription);
    impl PublishedKinds for Broken {
        fn kind(&self, n: &KindName) -> Option<&fs_kernel_types::TypeDescription> {
            if *n == KindName::document() {
                Some(&self.0)
            } else {
                BaseKinds.kind(n)
            }
        }
    }
    assert_eq!(run(&BaseKinds), vec![]);
    let mut bad = BaseKinds.kind(&KindName::document()).unwrap().clone();
    bad.fields.remove(3);
    assert!(
        run(&Broken(bad))
            .iter()
            .any(|x| x.rule == InheritRule::CreativeWorkBase)
    );
}
