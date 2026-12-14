//! Tests of `kit`: the shape checks, the words, the descriptions.
//!
//! Pattern: Table-driven test – every kit of `ALL` goes through the same checks.

use fs_kernel_types::kit::{ALL, Kit, KitField, MEASURE, PERSON_REF, WALL_TIME, WALL_TIME_KINDS};
use fs_kernel_types::{
    BasicRules, BasicType, BasicValue, LocalDateTime, ObjectId, PERSON_ART_WORDS, PersonArt,
};

const STD: &str = "https://example.org/std";
const F1: &[KitField] = &[KitField::new("a", BasicType::Text, STD).required()];

#[test]
fn every_kit_is_well_formed() {
    assert_eq!(ALL.len(), 3);
    for k in ALL {
        assert_eq!(k.version(), 1, "{}", k.name);
        assert_eq!(k.count(1), k.fields.len());
        assert_eq!(k.count(0), 0);
        assert!(k.fields.iter().all(|f| f.standard.len() > 3));
        assert_eq!(k.field_descriptions().len(), k.fields.len());
    }
}

#[test]
fn field_order_is_the_column_order() {
    let names = |k: &Kit| k.fields.iter().map(|f| f.name).collect::<Vec<_>>();
    assert_eq!(names(&PERSON_REF), ["id", "art", "abzug"]);
    assert_eq!(
        names(&WALL_TIME),
        ["kind", "local", "date", "zone", "zone_assumed"]
    );
    assert_eq!(names(&MEASURE), ["value", "scale", "unit"]);
}

#[test]
fn descriptions_are_lower_camel_with_choices() {
    let d = WALL_TIME.field_descriptions();
    assert_eq!(d[4].name, "zoneAssumed");
    assert!(d[4].required);
    assert_eq!(d[0].choices, WALL_TIME_KINDS);
    assert_eq!(d[0].basic, BasicType::Choice);
    assert!(!d[1].required);
    assert_eq!(PERSON_REF.field_descriptions()[1].choices, PERSON_ART_WORDS);
}

#[test]
fn every_person_art_has_exactly_one_word() {
    let all = [
        PersonArt::Profile,
        PersonArt::Person,
        PersonArt::Group,
        PersonArt::Organization,
    ];
    let words: Vec<_> = all.iter().map(|a| a.word()).collect();
    assert_eq!(words, PERSON_ART_WORDS);
}

#[test]
fn appended_field_counts_by_version() {
    const F2: &[KitField] = &[
        KitField::new("a", BasicType::Text, STD).required(),
        KitField::new("b", BasicType::Text, STD).since(2),
    ];
    let k = Kit::new("t", STD, "x/y", F2);
    assert_eq!((k.version(), k.count(1), k.count(2)), (2, 1, 2));
}

/// The fields live as long as the test process (the kit wants `'static`).
fn kit_of(fields: Vec<KitField>) -> Kit {
    Kit::new("t", STD, "x/y", Box::leak(fields.into_boxed_slice()))
}

#[test]
#[should_panic(expected = "appended field must not be required")]
fn required_appended_field_panics() {
    kit_of(vec![
        KitField::new("a", BasicType::Text, STD),
        KitField::new("b", BasicType::Text, STD).required().since(2),
    ]);
}

#[test]
#[should_panic(expected = "since never falls")]
fn falling_since_panics() {
    kit_of(vec![
        KitField::new("a", BasicType::Text, STD).since(2),
        KitField::new("b", BasicType::Text, STD),
    ]);
}

#[test]
#[should_panic(expected = "unique")]
fn duplicate_names_panic() {
    kit_of(vec![
        KitField::new("a", BasicType::Text, STD),
        KitField::new("a", BasicType::Text, STD),
    ]);
}

#[test]
#[should_panic(expected = "snake_case")]
fn camel_case_panics() {
    kit_of(vec![KitField::new("zoneAssumed", BasicType::Flag, STD)]);
}

#[test]
#[should_panic(expected = "choices exactly")]
fn choice_without_words_panics() {
    kit_of(vec![KitField::new("a", BasicType::Choice, STD)]);
}

#[test]
#[should_panic(expected = "choices exactly")]
fn words_without_choice_panics() {
    kit_of(vec![
        KitField::new("a", BasicType::Text, STD).choices(&["x"]),
    ]);
}

#[test]
#[should_panic(expected = "since starts at 1")]
fn since_zero_panics() {
    kit_of(vec![KitField::new("a", BasicType::Text, STD).since(0)]);
}

#[test]
fn single_field_kit_is_fine() {
    assert_eq!(kit_of(F1.to_vec()).count(1), 1);
}

#[test]
fn new_basic_types_have_rules() {
    let r = BasicRules::standard();
    assert_eq!(BasicType::LocalDateTime as u16, 24);
    assert_eq!(BasicType::ObjectId as u16, 25);
    assert_eq!(
        r.check(BasicType::LocalDateTime, " 2026-12-03T09:05:00 ", &[])
            .unwrap(),
        "2026-12-03T09:05:00"
    );
    assert!(
        r.check(BasicType::LocalDateTime, "2026-12-03T09:05:00Z", &[])
            .is_err()
    );
    assert!(LocalDateTime::parse("2026-12-03").is_err());
    let id = "0190f2c0-7b1e-7abc-8def-0123456789ab";
    assert_eq!(
        r.check(BasicType::ObjectId, &id.to_uppercase(), &[])
            .unwrap(),
        id
    );
    assert_eq!(ObjectId::parse(id).unwrap().canonical(), id);
    // The `uuid` crate also reads the plain 32-digit form; the canonical text is always hyphenated.
    assert_eq!(
        ObjectId::parse("0190f2c07b1e7abc8def0123456789ab")
            .unwrap()
            .canonical(),
        id
    );
    for bad in [
        "",
        "x",
        "0190f2c0-7b1e-4abc-8def-0123456789ab",
        "0190f2c0-7b1e-7abc-8def-0123456789a-",
    ] {
        assert!(r.check(BasicType::ObjectId, bad, &[]).is_err(), "{bad}");
    }
}

#[test]
fn every_person_art_word_is_read_back_and_no_other_word_is_read() {
    for &word in PERSON_ART_WORDS {
        assert_eq!(PersonArt::from_word(word).map(PersonArt::word), Some(word));
    }
    for word in ["machine", "", "Person", " person"] {
        assert_eq!(PersonArt::from_word(word), None, "{word:?}");
    }
}
