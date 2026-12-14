//! Value kinds: the words of the schema, the names, the parts and what the registry answers.
//!
//! Pattern: Specification (one case per promise of a signature; the shared checks are in `value_kinds_kit.rs`).

use fs_kernel_types::value_kind::{PART_NAME_MAX, STANDARD_NAME_MAX, VALUE_KIND_NAME_MAX};
use fs_kernel_types::{
    BasicKind, BasicRules, BasicType, CheckedName, Choices, Count, DescriptionProblem,
    FieldDescription, Held, KindName, Part, PartName, StandardName, TypeDescription, TypeProblem,
    TypeRegistry, ValueKind, ValueKindName, ValueKinds, WholeKind, Written,
};

const ONE: Count = Count {
    min: 0,
    max: Some(1),
};

fn name(text: &str) -> ValueKindName {
    ValueKindName::parse(text).unwrap()
}

fn part_name(text: &str) -> PartName {
    PartName::parse(text).unwrap()
}

fn written(part: &Part, text: &str) -> Result<String, TypeProblem> {
    part.check(&Written::new(text))
        .map(|c| c.as_str().to_owned())
}

fn field(name: &str, basic: BasicType) -> FieldDescription {
    FieldDescription::new(name, basic).label("thing.field")
}

fn person() -> TypeDescription {
    TypeDescription::new("Person", "fs-test", "RFC 9553 Card", "person")
        .field(field("email", BasicType::Email).required().multiple())
        .field(field("state", BasicType::Choice).choices(&["active", "idle"]))
        .field(field("home", BasicType::Reference).target("Location"))
        .field(field("link", BasicType::Reference))
}

#[test]
fn the_list_of_basic_types_is_the_schema() {
    let schema: Vec<BasicType> = (1u16..)
        .map_while(|number| BasicType::try_from(number).ok())
        .collect();
    assert_eq!(BasicType::ALL, schema.as_slice());
    assert_eq!(BasicType::try_from(0u16).ok(), Some(BasicType::Unknown));
}

#[test]
fn every_basic_type_has_a_word_a_rule_a_name_and_a_leaf() {
    let rules = BasicRules::standard();
    for &basic in BasicType::ALL {
        assert_eq!(rules.rule(basic).kind(), basic);
        assert_eq!(BasicType::from_word(basic.word()), Some(basic));
        let leaf = BasicKind::of(basic).unwrap();
        assert_eq!(leaf.name().as_basic(), Some(basic));
        assert_eq!(leaf.name().as_whole(), None);
        assert_eq!(leaf.name().as_str(), basic.word());
        assert_eq!(&name(basic.word()), leaf.name());
        assert_ne!(leaf.standard().as_str(), "");
        assert_eq!(leaf.parts(), []);
    }
    assert_eq!(BasicType::MultilineText.word(), "multilineText");
    assert_eq!(BasicType::Unknown.word(), "unknown");
    assert_eq!(BasicType::from_word("unknown"), None);
    assert_eq!(BasicType::from_word("Email"), None);
    assert!(BasicKind::of(BasicType::Unknown).is_none());
    assert_eq!(ValueKindName::basic(BasicType::Unknown), None);
}

#[test]
fn a_whole_name_is_a_narrow_kind_name() {
    let person = ValueKindName::whole(&KindName::parse("Person").unwrap()).unwrap();
    assert_eq!(person.as_basic(), None);
    assert_eq!(person.as_whole().map(CheckedName::as_str), Some("Person"));
    for bad in ["person", "A.b", "A-b", "A_b"] {
        let kind = KindName::parse(bad).unwrap();
        assert_eq!(ValueKindName::whole(&kind), Err(TypeProblem::Character));
    }
    assert!(name("Person") < name("email"));
}

#[test]
fn a_part_checks_its_own_values() {
    let list = Choices::of(&["a".to_owned(), "b".to_owned(), "a".to_owned()]).unwrap();
    assert_eq!(list.keys().collect::<Vec<_>>(), ["a", "b"]);
    let choice = Part::choice(part_name("c"), ONE, list).unwrap();
    assert_eq!(written(&choice, " b "), Ok("b".to_owned()));
    assert_eq!(written(&choice, "x"), Err(TypeProblem::NotInList));

    let whole = Part::inline(part_name("w"), name("Location"), ONE).unwrap();
    assert_eq!(written(&whole, "x"), Err(TypeProblem::NotALeaf));

    let referred = Part::referred(part_name("r"), name("Location"), ONE).unwrap();
    assert_eq!(written(&referred, "urn:x:1"), Ok("urn:x:1".to_owned()));
    assert!(written(&referred, "no id").is_err());
}

#[test]
fn the_constructors_hold_the_invariants() {
    assert_eq!(
        Part::inline(part_name("c"), name("choice"), ONE),
        Err(TypeProblem::Empty)
    );
    assert_eq!(
        Part::referred(part_name("r"), name("email"), ONE),
        Err(TypeProblem::NotInList)
    );
    assert!(Part::referred(part_name("r"), name("reference"), ONE).is_ok());
    assert_eq!(Choices::of(&[]), Err(TypeProblem::Empty));
    assert_eq!(
        Choices::of(&["Not A Key".to_owned()]),
        Err(TypeProblem::Character)
    );
}

#[test]
fn a_description_becomes_a_whole_once() {
    let whole = WholeKind::of(&person()).unwrap();
    assert_eq!(whole.name().as_str(), "Person");
    assert_eq!(whole.standard().as_str(), "RFC 9553 Card");
    let parts = whole.parts();
    let seen: Vec<_> = parts
        .iter()
        .map(|p| (p.name().as_str(), p.kind().as_str(), p.held()))
        .collect();
    assert_eq!(
        seen,
        [
            ("email", "email", Held::Inline),
            ("state", "choice", Held::Inline),
            ("home", "Location", Held::Referred),
            ("link", "reference", Held::Referred),
        ]
    );
    assert_eq!(parts[0].count(), Count { min: 1, max: None });
    assert_eq!(parts[1].count(), ONE);
    assert!(parts[1].choices().is_some() && parts[0].choices().is_none());
    assert_eq!(whole.check(&Written::new("x")), Err(TypeProblem::NotALeaf));

    let newer =
        TypeDescription::new("Thing", "p", "s", "thing").field(field("later", BasicType::Unknown));
    assert_eq!(
        WholeKind::of(&newer).unwrap().parts()[0].kind(),
        &name("text")
    );
}

#[test]
fn the_registry_refuses_what_is_no_whole() {
    let add = |d: TypeDescription| TypeRegistry::new().add(d).map(|_| ());
    let with_standard = |s: &str| TypeDescription::new("Thing", "p", s, "thing");
    assert_eq!(
        add(with_standard("")),
        Err(DescriptionProblem::NoStandard("Thing".to_owned()))
    );
    assert_eq!(
        add(with_standard("two\nlines")),
        Err(DescriptionProblem::BadStandard("Thing".to_owned()))
    );
    let long = "a".repeat(PART_NAME_MAX + 1);
    assert_eq!(
        add(with_standard("s").field(field(&long, BasicType::Text))),
        Err(DescriptionProblem::NameTooLong(format!("Thing.{long}")))
    );
    let target = "A".repeat(VALUE_KIND_NAME_MAX + 1);
    assert_eq!(
        add(with_standard("s").field(field("f", BasicType::Reference).target(&target))),
        Err(DescriptionProblem::BadName(target.clone()))
    );
    let fits = "a".repeat(PART_NAME_MAX);
    assert_eq!(
        add(with_standard("s").field(field(&fits, BasicType::Text))),
        Ok(())
    );
}

#[test]
fn the_registry_finds_leaves_and_wholes() {
    let mut registry = TypeRegistry::new();
    registry.add(person()).unwrap();
    let found = registry.find(&name("Person")).unwrap();
    assert_eq!(found.parts().len(), 4);
    assert_eq!(
        registry.find(&name("email")).unwrap().name(),
        &name("email")
    );
    assert!(registry.find(&name("Location")).is_none());
}

#[test]
fn a_count_allows_what_is_between() {
    let some = Count {
        min: 1,
        max: Some(2),
    };
    assert_eq!(
        [0, 1, 2, 3].map(|n| some.allows(n)),
        [false, true, true, false]
    );
    assert!(Count { min: 0, max: None }.allows(7));
}

#[test]
fn part_and_standard_names_have_their_form() {
    assert!(PartName::parse(&"a".repeat(PART_NAME_MAX)).is_ok());
    assert!(StandardName::parse(&"a".repeat(STANDARD_NAME_MAX)).is_ok());
    assert_eq!(StandardName::parse("  "), Err(TypeProblem::Empty));
    assert_eq!(TypeProblem::NotALeaf.code(), "value-kind.not-a-leaf");
}
