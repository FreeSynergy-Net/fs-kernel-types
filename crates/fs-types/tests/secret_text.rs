//! The basic word `secret`: the same rows as the other basic words, and the one thing it adds, that it is never shown.

use fs_kernel_types::{
    BasicRules, BasicType, BasicValue, SECRET_MARKER, SECRET_MAX, SecretText, TypeProblem,
};

#[test]
fn the_word_is_at_the_next_ordinal_and_known_by_name() {
    assert_eq!(BasicType::Secret as u16, 30);
    assert_eq!(BasicType::try_from(30).unwrap(), BasicType::Secret);
    assert_eq!(BasicType::Secret.word(), "secret");
    assert_eq!(BasicType::from_word("secret"), Some(BasicType::Secret));
    assert!(BasicType::ALL.contains(&BasicType::Secret));
}

#[test]
fn the_registry_has_its_own_rule_and_answers_only_the_marker() {
    let r = BasicRules::standard();
    assert_eq!(r.rule(BasicType::Secret).kind(), BasicType::Secret);
    assert_eq!(
        r.check(BasicType::Secret, "  Pa ss  ", &[]).unwrap(),
        SECRET_MARKER
    );
    assert_eq!(
        r.suggest(BasicType::Secret, "P", &["Pass"], &[]),
        Vec::<String>::new()
    );
}

#[test]
fn what_is_no_secret_is_refused_without_its_text() {
    let r = BasicRules::standard();
    let long = "a".repeat(SECRET_MAX + 1);
    for (typed, why) in [
        ("", TypeProblem::Empty),
        ("a\nb", TypeProblem::Character),
        ("a\0b", TypeProblem::Character),
        (long.as_str(), TypeProblem::TooLong),
    ] {
        assert_eq!(r.check(BasicType::Secret, typed, &[]).err(), Some(why));
    }
    assert!(SecretText::check(&"a".repeat(SECRET_MAX)).is_ok());
}

#[test]
fn a_secret_is_never_printed() {
    let s = SecretText::parse("hunter2").unwrap();
    assert_eq!(s.expose(), "hunter2");
    assert!(!format!("{s:?}").contains("hunter2"));
    assert!(!format!("{:#?}", Some(&s)).contains("hunter2"));
}

const CANARIES: [&str; 4] = [
    "CANARY-pass-7d3f",
    "q9",
    "  spaced CANARY  ",
    "tok_9f8e7d6c5b4a",
];

#[test]
fn the_generic_path_never_carries_the_typed_text() {
    let r = BasicRules::standard();
    for typed in CANARIES {
        let checked = r.check(BasicType::Secret, typed, &[]).unwrap();
        assert_eq!(checked, SECRET_MARKER, "check answered with something else");
        let parsed = SecretText::parse(typed).unwrap();
        assert_eq!(parsed.canonical(), SECRET_MARKER);
        for out in [
            checked,
            parsed.canonical(),
            format!("{parsed:?}"),
            format!("{:#?}", Some(&parsed)),
        ] {
            assert!(!out.contains(typed.trim()), "{out:?} holds the typed text");
        }
    }
}

#[test]
fn the_marker_does_not_depend_on_the_input() {
    let a = SecretText::parse("a").unwrap().canonical();
    let b = SecretText::parse(&"b".repeat(500)).unwrap().canonical();
    assert_eq!(a, b);
}

#[test]
fn only_expose_gives_the_text_out() {
    for typed in CANARIES {
        assert_eq!(SecretText::parse(typed).unwrap().expose(), typed);
    }
}
