//! Pattern: Arrange-Act-Assert (the computing form of a duration: nominal days and exact seconds, both ways).

use fs_kernel_types::{BasicValue as _, CalendarSpan, Duration, TypeProblem};

#[test]
fn a_duration_becomes_nominal_days_and_exact_seconds() {
    let span = Duration::parse("P1W2DT2H30M5S").unwrap().span().unwrap();
    assert_eq!((span.days(), span.secs()), (9, 9_005));
    assert_eq!(span.max_secs(), 9 * 25 * 3600 + 9_005);
}

#[test]
fn a_span_goes_back_to_the_same_duration() {
    for text in ["P1D", "PT1H", "P1DT2H30M", "PT0S"] {
        let d = Duration::parse(text).unwrap();
        assert_eq!(
            d.span().unwrap().to_duration().unwrap().canonical(),
            d.canonical(),
            "{text}"
        );
    }
}

#[test]
fn what_a_span_cannot_hold_is_refused() {
    assert_eq!(
        Duration::parse("PT1.5S").unwrap().span().unwrap_err(),
        TypeProblem::BadDuration
    );
    assert_eq!(
        CalendarSpan::new(0, -60)
            .unwrap()
            .to_duration()
            .unwrap_err(),
        TypeProblem::BadDuration
    );
    assert_eq!(
        CalendarSpan::new(3_650_001, 0).unwrap_err(),
        TypeProblem::OutOfRange
    );
    assert!(
        CalendarSpan::new(-1, -3600).is_ok(),
        "a negative span counts backwards"
    );
}
