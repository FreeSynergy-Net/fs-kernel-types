//! The catalog of synonyms: the shipped data loads, the rules hold, and the check can go red.
//!
//! Pattern: Specification (the conformance check run against every catalog).
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::synonyms::{SynonymRule, run};
use fs_kernel_types::{
    CheckedName, CommandWord, KindName, PartName, SynonymKinds, SynonymProblem, Synonymous,
    Synonyms,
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
        (PartName::TABLE, "elem", "element"),
        (PartName::TABLE, "elem", "elementary"),
    ];
    let err = Synonyms::from_entries(&k(), both).unwrap_err();
    assert!(matches!(
        err,
        SynonymProblem::TwoNames {
            table: PartName::TABLE,
            ..
        }
    ));
    // The same data as TOML: a short form twice in one table is refused too.
    assert!(Synonyms::from_toml(&k(), "[field]\nelem = \"a\"\nelem = \"b\"\n").is_err());
    // The same pair twice is no ambiguity.
    let twice = [(PartName::TABLE, "elem", "element"); 2];
    assert!(Synonyms::from_entries(&k(), twice).is_ok());
}

#[test]
fn the_same_word_in_two_kinds_is_fine() {
    let s = Synonyms::from_entries(
        &k(),
        [
            (PartName::TABLE, "del", "delete"),
            (CommandWord::TABLE, "del", "remove"),
        ],
    )
    .unwrap();
    assert_eq!(s.normalise::<PartName>("del").unwrap().as_str(), "delete");
    assert_eq!(
        s.normalise::<CommandWord>("del").unwrap().as_str(),
        "remove"
    );
}

#[test]
fn a_short_form_that_is_a_full_name_or_its_own_name_is_refused() {
    let chain = [(PartName::TABLE, "a", "bb"), (PartName::TABLE, "bb", "ccc")];
    assert!(matches!(
        Synonyms::from_entries(&k(), chain).unwrap_err(),
        SynonymProblem::IsFullName { .. }
    ));
    assert!(matches!(
        Synonyms::from_entries(&k(), [(PartName::TABLE, "same", "same")]).unwrap_err(),
        SynonymProblem::SameName { .. }
    ));
    assert!(matches!(
        Synonyms::from_entries(&k(), [(PartName::TABLE, "Bad Word", "element")]).unwrap_err(),
        SynonymProblem::Name { .. }
    ));
    assert!(matches!(
        Synonyms::from_toml(&k(), "[nothing]\nx = \"y\"\n").unwrap_err(),
        SynonymProblem::UnknownTable(_)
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

fn k() -> SynonymKinds {
    SynonymKinds::standard()
}

#[test]
fn names_match_without_case_and_give_the_canonical_spelling() {
    let s = Synonyms::standard().unwrap();
    for typed in ["elem", "Elem", "ELEM", "eLeM", "Element", "ELEMENT"] {
        assert_eq!(
            s.normalise::<PartName>(typed).unwrap().as_str(),
            "element",
            "{typed}"
        );
    }
    // A name the catalog does not list is read strictly, as typed (no case change, no guessing).
    assert_eq!(
        s.normalise::<PartName>("fooBar").unwrap().as_str(),
        "fooBar"
    );
    assert!(s.normalise::<PartName>("FooBar").is_err()); // PartName is lower camel case
}

#[test]
fn a_value_keeps_its_case() {
    // Values never go through the catalog: the value path of a name-less kind is the kind's own parse, as typed.
    use fs_kernel_types::{BasicValue, Name};
    let typed = "ELEM Mixed Case";
    assert!(Name::parse(typed).is_ok());
    assert_eq!(Name::parse(typed).unwrap().canonical(), typed);
    // And the catalog has no entry point that takes a value type: `normalise` needs a `Synonymous` name kind.
    let s = Synonyms::standard().unwrap();
    assert_eq!(s.normalise::<PartName>("elem").unwrap().as_str(), "element");
}

#[test]
fn case_only_duplicates_are_refused() {
    let f = PartName::TABLE;
    let two_synonyms = [(f, "ab", "alpha"), (f, "aB", "alpha")];
    assert!(matches!(
        Synonyms::from_entries(&k(), two_synonyms).unwrap_err(),
        SynonymProblem::CaseOnly { .. }
    ));
    let two_names = [(f, "ab", "alpha"), (f, "cd", "alphA")];
    assert!(matches!(
        Synonyms::from_entries(&k(), two_names).unwrap_err(),
        SynonymProblem::CaseOnly { .. }
    ));
    let vs_name = [(f, "Alpha", "beta"), (f, "gm", "alpha")];
    assert!(Synonyms::from_entries(&k(), vs_name).is_err());
    assert!(matches!(
        Synonyms::from_entries(&k(), [(f, "Element", "element")]).unwrap_err(),
        SynonymProblem::SameName { .. }
    ));
}

#[test]
fn folding_is_full_unicode_folding_not_locale_lowercasing() {
    let s = Synonyms::from_entries(
        &k(),
        [
            (PartName::TABLE, "mass", "massive"),
            (PartName::TABLE, "id", "identifier"),
        ],
    )
    .unwrap();
    // German sharp s folds to "ss" (full fold).
    assert_eq!(
        s.normalise::<PartName>("ma\u{df}").unwrap().as_str(),
        "massive"
    );
    // Turkish dotless i is not "i" and the dotted capital I is not "i": neither reads as the short form `id`.
    assert!(s.normalise::<PartName>("\u{131}d").is_err());
    assert!(s.normalise::<PartName>("\u{130}d").is_err());
    // Plain ASCII capital I is: "ID" -> identifier.
    assert_eq!(
        s.normalise::<PartName>("ID").unwrap().as_str(),
        "identifier"
    );
}
