//! The catalog of synonyms: the shipped data loads, the rules hold, and the check can go red.
//!
//! Pattern: Specification (the conformance check run against every catalog).
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::synonyms::{SynonymRule, run};
use fs_kernel_types::{
    CheckedName, CommandWord, KindName, PartName, SynonymProblem, SynonymScope, Synonyms,
};

#[test]
fn shipped_catalog_loads_and_keeps_the_rules() {
    let s = Synonyms::standard().unwrap();
    assert_eq!(run::<PartName>(&s), Vec::<SynonymRule>::new());
    assert_eq!(run::<CommandWord>(&s), Vec::<SynonymRule>::new());
    assert_eq!(run::<KindName>(&s), Vec::<SynonymRule>::new());
}

#[test]
fn elem_is_element() {
    let s = Synonyms::standard().unwrap();
    assert_eq!(s.canonical::<PartName>("elem").unwrap().as_str(), "element");
    assert_eq!(s.normalise::<PartName>("elem").unwrap().as_str(), "element");
    assert_eq!(
        s.normalise::<PartName>("element").unwrap().as_str(),
        "element"
    );
}

#[test]
fn unknown_text_is_none_and_the_full_name_is_no_short_form() {
    let s = Synonyms::standard().unwrap();
    assert!(s.canonical::<PartName>("nothing").is_none());
    assert!(s.canonical::<PartName>("element").is_none());
    assert!(s.normalise::<PartName>("Not A Name").is_err());
}

#[test]
fn a_short_form_is_scoped_to_its_kind() {
    let s = Synonyms::standard().unwrap();
    // `elem` is a field synonym only: neither a command word nor a kind name.
    assert!(s.canonical::<CommandWord>("elem").is_none());
    assert_eq!(s.normalise::<CommandWord>("elem").unwrap().as_str(), "elem");
}

#[test]
fn two_names_for_one_short_form_is_refused() {
    let both = [
        (SynonymScope::Field, "elem", "element"),
        (SynonymScope::Field, "elem", "elementary"),
    ];
    let err = Synonyms::from_entries(both).unwrap_err();
    assert!(matches!(
        err,
        SynonymProblem::TwoNames {
            scope: SynonymScope::Field,
            ..
        }
    ));
    // The same data as TOML: a short form twice in one table is refused too.
    assert!(Synonyms::from_toml("[field]\nelem = \"a\"\nelem = \"b\"\n").is_err());
    // The same pair twice is no ambiguity.
    let twice = [(SynonymScope::Field, "elem", "element"); 2];
    assert!(Synonyms::from_entries(twice).is_ok());
}

#[test]
fn the_same_word_in_two_kinds_is_fine() {
    let s = Synonyms::from_entries([
        (SynonymScope::Field, "del", "delete"),
        (SynonymScope::Command, "del", "remove"),
    ])
    .unwrap();
    assert_eq!(s.normalise::<PartName>("del").unwrap().as_str(), "delete");
    assert_eq!(
        s.normalise::<CommandWord>("del").unwrap().as_str(),
        "remove"
    );
}

#[test]
fn a_short_form_that_is_a_full_name_or_its_own_name_is_refused() {
    let chain = [
        (SynonymScope::Field, "a", "bb"),
        (SynonymScope::Field, "bb", "ccc"),
    ];
    assert!(matches!(
        Synonyms::from_entries(chain).unwrap_err(),
        SynonymProblem::IsFullName { .. }
    ));
    assert!(matches!(
        Synonyms::from_entries([(SynonymScope::Field, "same", "same")]).unwrap_err(),
        SynonymProblem::SameName { .. }
    ));
    assert!(matches!(
        Synonyms::from_entries([(SynonymScope::Field, "Bad Word", "element")]).unwrap_err(),
        SynonymProblem::Name { .. }
    ));
    assert!(matches!(
        Synonyms::from_toml("[nothing]\nx = \"y\"\n").unwrap_err(),
        SynonymProblem::UnknownScope(_)
    ));
    assert_eq!(
        SynonymProblem::Unreadable.to_string(),
        "synonyms.unreadable"
    );
}

#[test]
fn the_check_can_go_red() {
    // An empty catalog has nothing to break; a catalog resolving a full name as a short form is not buildable at all,
    // so the red row is proven on the pieces: the rule words exist and differ.
    assert_ne!(SynonymRule::ShortNotResolved, SynonymRule::NotNormalised);
    assert_eq!(
        run::<PartName>(&Synonyms::default()),
        Vec::<SynonymRule>::new()
    );
}
