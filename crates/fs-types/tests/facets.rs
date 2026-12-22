//! Conformance kit of the facets (CUT-object-facets §5): the shipped data resolves as the cut says. Pattern: Conformance kit – one row per rule.

use fs_kernel_types::describe::facets::{FacetProblem, Facets};
use fs_kernel_types::{CheckedName as _, KindName};

fn names(list: &[&str]) -> Vec<KindName> {
    list.iter().map(|n| KindName::parse(n).unwrap()).collect()
}

fn joined(extends: &[&str]) -> Vec<String> {
    let r = Facets::shipped()
        .resolve(&names(extends))
        .expect("resolves");
    r.sets
        .iter()
        .map(|s| format!("{}@{}", s.name(), s.version()))
        .collect()
}

#[test]
fn row1_object_alone_answers_get_and_list_only() {
    assert_eq!(joined(&["Object"]), ["records.read@2"]);
}

#[test]
fn row2_object_and_standard_answer_the_old_all_set() {
    let mut got = joined(&["Object", "Standard"]);
    got.sort();
    let mut want = [
        "records.read@2",
        "records@1",
        "records.trash@1",
        "records.versions@1",
        "clone@1",
        "merge@1",
        "archive@1",
        "search@1",
        "feed@1",
    ]
    .map(String::from)
    .to_vec();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn row3_secret_and_standard_are_refused_and_both_paths_are_named() {
    let err = Facets::shipped()
        .resolve(&names(&["Object", "Standard", "Secret"]))
        .expect_err("a secret kind never joins clone, merge, search ...");
    let FacetProblem::Forbidden {
        set,
        joined_by,
        forbidden_by,
    } = err
    else {
        panic!("{err:?}")
    };
    assert!(["clone", "merge", "archive", "search", "feed"].contains(&set.as_str()));
    assert_eq!(joined_by.first().map(KindName::as_str), Some("Standard"));
    assert_eq!(forbidden_by.first().map(KindName::as_str), Some("Secret"));
    assert_eq!(forbidden_by.last().map(KindName::as_str), Some("Sensitive"));
}

#[test]
fn row4_a_set_reached_through_two_facets_is_joined_once() {
    let got = joined(&["Object", "Standard", "Versioned", "Trashable"]);
    assert_eq!(
        got.iter()
            .filter(|s| s.starts_with("records.versions"))
            .count(),
        1
    );
    assert_eq!(
        got.iter()
            .filter(|s| s.starts_with("records.trash"))
            .count(),
        1
    );
}

#[test]
fn row5_a_synced_kind_never_becomes_writable() {
    assert!(
        Facets::shipped()
            .resolve(&names(&["Object", "Synced"]))
            .is_ok()
    );
    for writable in ["Writable", "Trashable", "Standard"] {
        let err = Facets::shipped()
            .resolve(&names(&["Object", "Synced", writable]))
            .expect_err(writable);
        assert!(matches!(err, FacetProblem::Forbidden { .. }), "{writable}");
    }
}

#[test]
fn row6_the_guarantees_carry_their_audience_and_store_needs() {
    let facets = Facets::shipped();
    let r = facets
        .resolve(&names(&["Object", "Trashable", "Secret", "PersonsOnly"]))
        .unwrap();
    assert_eq!(r.audience, ["persons_only"]);
    assert_eq!(r.requires_store, ["erase"]);
    assert!(
        r.joins("records.forget"),
        "Forgettable restates purge as the real erase"
    );
    for clone_like in [
        "clone",
        "merge",
        "links",
        "archive",
        "records.exchange",
        "search",
        "feed",
    ] {
        assert!(r.forbids.iter().any(|f| f == clone_like), "{clone_like}");
    }
    let human = facets.resolve(&names(&["HumanOnly"])).unwrap();
    assert_eq!(human.audience, ["human_only"]);
}

#[test]
fn row7_the_collection_kinds_add_their_sets_to_the_base_kind() {
    assert_eq!(joined(&["Collection"]), ["items@1", "records.read@2"]);
    assert_eq!(
        joined(&["OrderedCollection"]),
        ["items@1", "ordering@1", "records.read@2"]
    );
}

#[test]
fn row8_a_name_that_is_no_entry_adds_nothing() {
    let r = Facets::shipped().resolve(&names(&["Profile"])).unwrap();
    assert!(r.sets.is_empty() && r.forbids.is_empty());
}

#[test]
fn row9_bad_data_is_refused_with_the_name() {
    let kind = |k: &str| KindName::parse(k).unwrap();
    assert!(matches!(
        Facets::read("kinds = 3 ["),
        Err(FacetProblem::Unreadable(_))
    ));
    let twice = "[[kinds]]\nkind = \"A\"\n[[kinds]]\nkind = \"A\"\n";
    assert_eq!(
        Facets::read(twice).unwrap_err(),
        FacetProblem::Duplicate(kind("A"))
    );
    let unknown = "[[kinds]]\nkind = \"A\"\nextends = [\"Nope\"]\n";
    assert_eq!(
        Facets::read(unknown).unwrap_err(),
        FacetProblem::UnknownParent {
            kind: kind("A"),
            parent: kind("Nope")
        }
    );
    let cycle =
        "[[kinds]]\nkind = \"A\"\nextends = [\"B\"]\n[[kinds]]\nkind = \"B\"\nextends = [\"A\"]\n";
    let facets = Facets::read(cycle).unwrap();
    assert!(matches!(
        facets.resolve(&[kind("A")]),
        Err(FacetProblem::Cycle(_))
    ));
    let bad = "[[kinds]]\nkind = \"a b\"\n";
    assert!(matches!(Facets::read(bad), Err(FacetProblem::BadName(_))));
    let no_version = "[[kinds]]\nkind = \"A\"\nsets = [{ set = \"x\" }]\n";
    assert!(matches!(
        Facets::read(no_version),
        Err(FacetProblem::Unreadable(_))
    ));
}

#[test]
fn row10_every_shipped_facet_resolves_alone() {
    // a facet that cannot even stand alone would refuse every kind that extends it
    let facets = Facets::shipped();
    for name in [
        "Object",
        "Writable",
        "Trashable",
        "Versioned",
        "Cloneable",
        "Mergeable",
        "Archivable",
        "Linkable",
        "Collection",
        "OrderedCollection",
        "Searchable",
        "Exchangeable",
        "Observable",
        "Valued",
        "Standard",
        "Sensitive",
        "PersonsOnly",
        "Forgettable",
        "Secret",
        "HumanOnly",
        "Synced",
    ] {
        let kind = KindName::parse(name).unwrap();
        assert!(facets.get(&kind).is_some(), "{name} is an entry");
        facets
            .resolve(&[kind])
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    }
}
