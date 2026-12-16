//! The basic word `secret`: the same rows as the other basic words, and the one thing it adds, that it is never shown.

use fs_kernel_types::{BasicRules, BasicType, BasicValue, SECRET_MAX, SecretText, TypeProblem};

#[test]
fn the_word_is_at_the_next_ordinal_and_known_by_name() {
    assert_eq!(BasicType::Secret as u16, 30);
    assert_eq!(BasicType::try_from(30).unwrap(), BasicType::Secret);
    assert_eq!(BasicType::Secret.word(), "secret");
    assert_eq!(BasicType::from_word("secret"), Some(BasicType::Secret));
    assert!(BasicType::ALL.contains(&BasicType::Secret));
}

#[test]
fn the_registry_has_its_own_rule_and_keeps_the_text_as_typed() {
    let r = BasicRules::standard();
    assert_eq!(r.rule(BasicType::Secret).kind(), BasicType::Secret);
    assert_eq!(
        r.check(BasicType::Secret, "  Pa ss  ", &[]).unwrap(),
        "  Pa ss  "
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
