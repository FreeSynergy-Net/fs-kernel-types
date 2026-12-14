//! The shared check of checked names, run over `KindKey`, `CommandKey`, `CommandWord` and `ProviderName`.
//!
//! Pattern: Specification (the conformance check run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{
    COMMAND_KEY_MAX, COMMAND_WORD_MAX, CommandKey, CommandWord, KIND_KEY_MAX, KindKey,
    PROVIDER_NAME_MAX, ProviderName, check_name,
};

fn characters<'a>(texts: &[&'a str]) -> Vec<(&'a str, TypeProblem)> {
    texts.iter().map(|t| (*t, TypeProblem::Character)).collect()
}

#[test]
fn kind_key_passes_the_check_of_checked_names() {
    let longest = "a".repeat(KIND_KEY_MAX);
    let longer = format!("{longest}a");
    let good = ["task", "note.document", "a-b_c.1", "a", &longest];
    let mut bad = characters(&[
        "Task",
        "1note",
        ".note",
        "-a",
        "a b",
        "nöte",
        "a*",
        "task ",
        "a.",
        "note.",
        "note..doc",
    ]);
    bad.push((&longer, TypeProblem::TooLong));
    assert_eq!(check_name::<KindKey>(&good, &bad), []);
}

#[test]
fn command_key_passes_the_check_of_checked_names() {
    let longest = format!("a.{}", "b".repeat(COMMAND_KEY_MAX - 2));
    let longer = format!("{longest}b");
    let good = ["person.update", "planning.column.create", "x.9", &longest];
    let mut bad = characters(&[
        "person",
        ".update",
        "person.",
        "person..update",
        "Person.update",
        "person.*",
        "1a.b",
        "a.b ",
    ]);
    bad.push((&longer, TypeProblem::TooLong));
    assert_eq!(check_name::<CommandKey>(&good, &bad), []);
}

#[test]
fn command_word_passes_the_check_of_checked_names() {
    let longest = "b".repeat(COMMAND_WORD_MAX);
    let longer = format!("{longest}b");
    let good = ["create", "member.add", "9", "-a", "_a", &longest];
    let mut bad = characters(&[
        ".create", "create.", "a..b", "Create", "a b", "*", "a/b", "créer", "create ",
    ]);
    bad.push((&longer, TypeProblem::TooLong));
    assert_eq!(check_name::<CommandWord>(&good, &bad), []);
}

#[test]
fn provider_name_passes_the_check_of_checked_names() {
    assert_eq!(PROVIDER_NAME_MAX, 128);
    let longest = "a".repeat(PROVIDER_NAME_MAX);
    let longer = format!("{longest}a");
    let good = ["net.example.catalog", "A-b_c.1", "a", "a..b.", &longest];
    let mut bad = characters(&[
        "1a", ".a", "-a", "_a", "a b", "a/b", "a:b", "a*", "nét", "a ", " a", "a\n",
    ]);
    bad.push((&longer, TypeProblem::TooLong));
    bad.push(("", TypeProblem::Empty));
    assert_eq!(check_name::<ProviderName>(&good, &bad), []);
}
