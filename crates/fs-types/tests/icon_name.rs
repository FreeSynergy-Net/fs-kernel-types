//! `IconName`: the row set every freedesktop-style icon name must keep.

use IconNameProblem::{BadCharacter, BadDot, BadStart, Empty, TooLong};
use fs_kernel_types::{ICON_NAME_MAX, IconName, IconNameProblem};

const GOOD: [&str; 9] = [
    "net.freesynergy.starter",
    "a.b",
    "document-save",
    "edit-copy-symbolic",
    "x-office-calendar",
    "a",
    "draw_line",
    "go-next2",
    "folder-3d",
];

const BAD: [(&str, IconNameProblem); 17] = [
    ("", Empty),
    ("Document-save", BadStart),
    ("-symbolic", BadStart),
    ("_a", BadStart),
    ("1a", BadStart),
    ("../secret", BadStart),
    ("document save", BadCharacter),
    ("document-Save", BadCharacter),
    ("a/b", BadCharacter),
    ("A", BadStart),
    ("aé", BadCharacter),
    ("a\\b", BadCharacter),
    ("a..b", BadDot),
    (".a", BadStart),
    ("a.", BadDot),
    ("müll", BadCharacter),
    ("a\n", BadCharacter),
];

#[test]
fn a_good_name_is_kept_as_written() {
    for text in GOOD {
        let name = IconName::parse(text).unwrap();
        assert_eq!(name.as_str(), text);
        assert_eq!(name.to_string(), text);
    }
}

#[test]
fn what_is_no_name_is_told_why() {
    for (text, why) in BAD {
        assert_eq!(IconName::parse(text), Err(why), "{text:?}");
    }
}

#[test]
fn the_length_limit_is_the_constant() {
    assert_eq!(ICON_NAME_MAX, 64);
    assert!(IconName::parse(&"a".repeat(ICON_NAME_MAX)).is_ok());
    assert_eq!(
        IconName::parse(&"a".repeat(ICON_NAME_MAX + 1)),
        Err(TooLong)
    );
}

#[test]
fn names_compare_by_value_and_problems_have_codes() {
    assert_eq!(IconName::parse("a-b"), IconName::parse("a-b"));
    assert!(IconName::parse("a-b").unwrap() < IconName::parse("a-c").unwrap());
    assert_eq!(Empty.code(), "icon-name.empty");
    assert_eq!(BadCharacter.to_string(), "icon-name.bad-character");
}
