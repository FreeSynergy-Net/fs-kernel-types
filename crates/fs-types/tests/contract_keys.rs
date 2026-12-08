//! `KindKey` and `CommandKey`: their forms, the one join of a kind and a word, and the lookup by text.
//!
//! Pattern: Specification (one case per promise of a signature; the shared `check_name` runs in `contract_keys_kit.rs`).

use std::collections::{BTreeMap, HashSet};

use fs_types::TypeProblem;
use fs_types::contract_name::{
    COMMAND_KEY_MAX, COMMAND_WORD_MAX, CheckedName, CommandKey, CommandWord, KIND_KEY_MAX, KindKey,
};

const GOOD_KINDS: [&str; 6] = ["task", "note.document", "a-b_c.1", "a", "z9", "a."];

const BAD_KINDS: [&str; 14] = [
    "Task",
    "tasK",
    "1note",
    ".note",
    "-a",
    "_a",
    "note document",
    "nöte",
    "a/b",
    "a*",
    "a:b",
    " task",
    "task ",
    "a\n",
];

const GOOD_KEYS: [&str; 5] = [
    "person.update",
    "planning.column.create",
    "a.b",
    "a-1_b.2",
    "x.9",
];

const BAD_KEYS: [&str; 19] = [
    "person",
    ".update",
    "person.",
    "person..update",
    "Person.update",
    "person.Update",
    "person.*",
    "person update",
    "person. update",
    "1a.b",
    "-a.b",
    "_a.b",
    "a/b.c",
    "a:b.c",
    "pérson.get",
    " a.b",
    "a.b ",
    "a.b\n",
    "a.b\0",
];

fn longest_kind() -> String {
    "a".repeat(KIND_KEY_MAX)
}

fn longest_key() -> String {
    format!("a.{}", "b".repeat(COMMAND_KEY_MAX - 2))
}

fn kind(text: &str) -> KindKey {
    KindKey::parse(text).unwrap()
}

fn key(text: &str) -> CommandKey {
    CommandKey::parse(text).unwrap()
}

#[test]
fn a_kind_key_keeps_a_good_key_and_refuses_the_rest() {
    assert_eq!(KIND_KEY_MAX, 64);
    for text in GOOD_KINDS.into_iter().chain([longest_kind().as_str()]) {
        assert_eq!(kind(text).as_str(), text);
        assert_eq!(kind(text).to_string(), text);
    }
    assert_eq!(KindKey::parse(""), Err(TypeProblem::Empty));
    assert_eq!(
        KindKey::parse(&format!("{}a", longest_kind())),
        Err(TypeProblem::TooLong)
    );
    for text in BAD_KINDS {
        assert_eq!(
            KindKey::parse(text),
            Err(TypeProblem::Character),
            "{text:?}"
        );
    }
}

#[test]
fn a_command_key_keeps_a_good_key_and_refuses_the_rest() {
    assert_eq!(COMMAND_KEY_MAX, 128);
    for text in GOOD_KEYS.into_iter().chain([longest_key().as_str()]) {
        assert_eq!(key(text).as_str(), text);
        assert_eq!(key(text).to_string(), text);
    }
    assert_eq!(CommandKey::parse(""), Err(TypeProblem::Empty));
    assert_eq!(
        CommandKey::parse(&format!("{}b", longest_key())),
        Err(TypeProblem::TooLong)
    );
    for text in BAD_KEYS {
        assert_eq!(
            CommandKey::parse(text),
            Err(TypeProblem::Character),
            "{text:?}"
        );
    }
}

#[test]
fn of_joins_a_kind_and_a_word() {
    let task = kind("task");
    assert_eq!(
        CommandKey::of(&task, "create").unwrap().as_str(),
        "task.create"
    );
    assert_eq!(
        CommandKey::of(&task, "member.add").unwrap().as_str(),
        "task.member.add"
    );
}

#[test]
fn of_refuses_what_makes_no_key() {
    let task = kind("task");
    for word in ["", ".create", "create.", "Create", "a b", "*"] {
        assert_eq!(
            CommandKey::of(&task, word),
            Err(TypeProblem::Character),
            "{word:?}"
        );
    }
    let fits = "b".repeat(COMMAND_KEY_MAX - "task.".len());
    assert!(CommandKey::of(&task, &fits).is_ok());
    assert_eq!(
        CommandKey::of(&task, &format!("{fits}b")),
        Err(TypeProblem::TooLong)
    );
    // A kind key may end in a dot; the join then has an empty part.
    assert_eq!(
        CommandKey::of(&kind("a."), "b"),
        Err(TypeProblem::Character)
    );
}

#[test]
fn word_of_answers_only_for_the_kind_the_key_starts_with() {
    assert_eq!(key("task.create").word_of(&kind("task")), Some("create"));
    assert_eq!(key("task.create").word_of(&kind("tas")), None);
    assert_eq!(key("task.create").word_of(&kind("board")), None);
    assert_eq!(key("task.create").word_of(&kind("task.create")), None);
    let long = key("note.document.create");
    assert_eq!(long.word_of(&kind("note")), Some("document.create"));
    assert_eq!(long.word_of(&kind("note.document")), Some("create"));
}

#[test]
fn a_map_and_a_set_of_keys_are_asked_with_text() {
    let map = BTreeMap::from([(key("task.create"), 1), (key("task.get"), 2)]);
    let set = HashSet::from([key("task.create")]);
    assert_eq!(map.get("task.get"), Some(&2));
    assert!(set.contains("task.create"));
    for text in ["task.delete", "Task.create", "task", "", "task.create "] {
        assert_eq!(map.get(text), None, "{text:?}");
        assert!(!set.contains(text), "{text:?}");
    }
}

fn word(text: &str) -> CommandWord {
    CommandWord::parse(text).unwrap()
}

#[test]
fn joined_makes_the_same_key_as_the_text_of_the_word() {
    let task = kind("task");
    assert_eq!(
        CommandKey::joined(&task, &word("member.add")),
        Ok(key("task.member.add"))
    );
    let longest = word(&"b".repeat(COMMAND_WORD_MAX));
    assert!(CommandKey::joined(&kind("a"), &longest).is_ok());
    assert_eq!(
        CommandKey::joined(&task, &longest),
        Err(TypeProblem::TooLong)
    );
    assert_eq!(
        CommandKey::joined(&kind("a."), &word("b")),
        Err(TypeProblem::Character)
    );
}

#[test]
fn word_for_gives_the_word_as_an_object() {
    let long = key("note.document.create");
    assert_eq!(long.word_for(&kind("note")), Some(word("document.create")));
    assert_eq!(long.word_for(&kind("note.document")), Some(word("create")));
    assert_eq!(long.word_for(&kind("board")), None);
    let longest = key(&longest_key());
    assert!(longest.word_for(&kind("a")).is_some());
}
