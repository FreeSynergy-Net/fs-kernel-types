//! The basic words `line` and `prose`: the same word rows as the other basic words; each names a whole (`Line` and
//! `Prose`), so no single typed text is a value of it.

use fs_kernel_types::{BasicRules, BasicType, TypeProblem};

const WORDS: [(BasicType, &str, u16); 2] = [
    (BasicType::Line, "line", 31),
    (BasicType::Prose, "prose", 32),
];

#[test]
fn both_words_parse_and_round_trip_their_name() {
    for (kind, word, ordinal) in WORDS {
        assert_eq!(kind as u16, ordinal);
        assert_eq!(BasicType::try_from(ordinal).unwrap(), kind);
        assert_eq!(kind.word(), word);
        assert_eq!(BasicType::from_word(word), Some(kind));
        assert!(BasicType::ALL.contains(&kind));
    }
}

#[test]
fn unknown_words_are_refused_and_the_old_words_are_unchanged() {
    for word in ["lines", "Line", "unknown", "", "translated"] {
        assert_eq!(BasicType::from_word(word), None, "{word}");
    }
    assert_eq!(BasicType::from_word("text"), Some(BasicType::Text));
    assert_eq!(BasicType::from_word("secret"), Some(BasicType::Secret));
    assert_eq!(BasicType::Secret as u16, 30);
}

#[test]
fn each_is_a_whole_no_typed_text_is_a_value_of() {
    let rules = BasicRules::standard();
    for (kind, _, _) in WORDS {
        assert_eq!(rules.rule(kind).kind(), kind);
        assert_eq!(
            rules.check(kind, "Hello", &[]).err(),
            Some(TypeProblem::NotALeaf)
        );
        assert_eq!(rules.suggest(kind, "H", &["Hello"], &[]).len(), 0);
    }
}
