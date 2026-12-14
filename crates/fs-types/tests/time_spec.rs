//! `TimeSpec` and `TimeSpan`: built from the instant, day and duration types that already exist.

use fs_kernel_types::{TimeSpan, TimeSpec, TypeProblem};

fn ts(s: &str) -> TimeSpec {
    TimeSpec::parse(s).unwrap()
}

#[test]
fn three_forms_read_and_write_one_text() {
    for t in [
        "2026-12-24T18:00:00+01:00",
        "2026-12-24",
        "P14D",
        "P1WT1H",
        "2026-12-24T17:00:00Z",
    ] {
        assert_eq!(ts(t).canonical(), t);
    }
    assert!(matches!(ts("P14D"), TimeSpec::After(_)));
    assert!(matches!(ts("2026-12-24"), TimeSpec::On(_)));
    assert!(matches!(ts("2026-12-24T18:00:00Z"), TimeSpec::At(_)));
}

#[test]
fn bad_text_gives_the_code_of_the_form() {
    assert_eq!(TimeSpec::parse("P1Y"), Err(TypeProblem::BadDuration));
    assert_eq!(TimeSpec::parse("2026-13-40"), Err(TypeProblem::BadDate));
    assert_eq!(TimeSpec::parse("tomorrow"), Err(TypeProblem::BadDateTime));
}

#[test]
fn only_the_same_kind_has_an_order() {
    use std::cmp::Ordering::{Greater, Less};
    assert_eq!(ts("2026-12-01").order(&ts("2026-12-02")), Some(Less));
    assert_eq!(
        ts("2026-12-24T18:00:00+01:00").order(&ts("2026-12-24T16:00:00Z")),
        Some(Greater)
    );
    assert_eq!(ts("2026-12-01").order(&ts("2026-12-01T00:00:00Z")), None);
    assert_eq!(ts("P1D").order(&ts("P2D")), None);
}

#[test]
fn a_span_may_not_end_before_it_begins() {
    let ok = TimeSpan::new(
        Some(ts("2026-12-01")),
        Some(ts("2026-12-02")),
        Some(ts("P14D")),
    );
    assert!(ok.is_ok());
    assert_eq!(
        TimeSpan::new(Some(ts("2026-12-02")), Some(ts("2026-12-01")), None),
        Err(TypeProblem::OutOfRange)
    );
    // Different kinds: no guess, so no refusal.
    assert!(TimeSpan::new(Some(ts("2026-12-02")), Some(ts("P1D")), None).is_ok());
    assert_eq!(TimeSpan::default().begin, None);
}
