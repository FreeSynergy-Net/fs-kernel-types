//! `ActivityKind`: the stored words are stable, an unknown word is refused.

use fs_kernel_types::{ActivityKind, TypeProblem};

const WORDS: [&str; 16] = [
    "Create",
    "Update",
    "Delete",
    "Add",
    "Remove",
    "Offer",
    "Accept",
    "Reject",
    "Undo",
    "Read",
    "Invite",
    "TentativeAccept",
    "Join",
    "Leave",
    "Like",
    "Move",
];

#[test]
fn words_are_stable_both_ways() {
    let words: Vec<_> = ActivityKind::ALL.iter().map(|k| k.as_str()).collect();
    assert_eq!(words, WORDS);
    for kind in ActivityKind::ALL {
        assert_eq!(kind.as_str().parse::<ActivityKind>(), Ok(*kind));
    }
}

#[test]
fn an_unknown_word_is_refused() {
    for bad in ["", "create", "Create ", "Announce", "Follow"] {
        assert_eq!(
            bad.parse::<ActivityKind>(),
            Err(TypeProblem::NotInList),
            "{bad}"
        );
    }
}

#[test]
fn four_kinds_change_state() {
    let changing: Vec<_> = ActivityKind::ALL
        .iter()
        .filter(|k| k.changes_state())
        .map(|k| k.as_str())
        .collect();
    assert_eq!(changing, ["Create", "Update", "Delete", "Undo"]);
}

#[cfg(feature = "serde")]
#[test]
fn serde_writes_the_word() {
    for kind in ActivityKind::ALL {
        let json = serde_json::to_string(kind).unwrap();
        assert_eq!(json, format!("\"{}\"", kind.as_str()));
        assert_eq!(serde_json::from_str::<ActivityKind>(&json).unwrap(), *kind);
    }
    assert!(serde_json::from_str::<ActivityKind>("\"Announce\"").is_err());
}
