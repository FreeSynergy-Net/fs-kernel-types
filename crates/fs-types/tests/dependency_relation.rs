//! `DependencyRelation`: the four RFC 9253 words round-trip and nothing else is a relation.
//! Pattern: Conformance rows.

use fs_kernel_types::{DEPENDENCY_RELATIONS, DependencyRelation, TypeProblem};

#[test]
fn every_word_round_trips() {
    for (relation, word) in DEPENDENCY_RELATIONS {
        assert_eq!(relation.word(), *word);
        assert_eq!(DependencyRelation::from_word(word), Some(*relation));
        assert_eq!(word.parse::<DependencyRelation>(), Ok(*relation));
    }
}

#[test]
fn all_four_variants_have_their_word() {
    assert_eq!(DEPENDENCY_RELATIONS.len(), 4);
    assert_eq!(DependencyRelation::FinishToStart.word(), "finish-to-start");
    assert_eq!(DependencyRelation::StartToStart.word(), "start-to-start");
    assert_eq!(
        DependencyRelation::FinishToFinish.word(),
        "finish-to-finish"
    );
    assert_eq!(DependencyRelation::StartToFinish.word(), "start-to-finish");
}

#[test]
fn unknown_empty_upper_case_and_spaced_words_are_refused() {
    for bad in [
        "",
        "FINISH-TO-START",
        "Finish-To-Start",
        "finishtostart",
        "finish_to_start",
        " finish-to-start",
        "finish-to-start ",
        "finish to start",
        "depends-on",
    ] {
        assert_eq!(DependencyRelation::from_word(bad), None, "{bad:?}");
        assert_eq!(
            bad.parse::<DependencyRelation>(),
            Err(TypeProblem::NotInList),
            "{bad:?}"
        );
    }
}
