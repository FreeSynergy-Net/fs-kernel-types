//! Pattern: Arrange-Act-Assert (the typed recurrence rule moved down from fs-jscalendar keeps its plain shape).

use fs_kernel_types::{Frequency, NDay, RecurrenceRule, RuleEnd, Skip, Weekday};

#[test]
fn a_plain_rule_repeats_every_interval_weeks_start_on_monday_and_it_never_ends() {
    let rule = RecurrenceRule::every(Frequency::Weekly, 2);
    assert_eq!(rule.interval, 2);
    assert_eq!(rule.first_day_of_week, Weekday::Mo);
    assert_eq!(rule.skip, Skip::Omit);
    assert_eq!(rule.end, RuleEnd::Never);
    assert!(rule.by_day.is_empty() && rule.by_month.is_empty());
}

#[test]
fn a_rule_is_a_value_that_compares_and_clones() {
    let mut rule = RecurrenceRule::every(Frequency::Monthly, 1);
    rule.by_day.push(NDay {
        day: Weekday::Fr,
        nth: Some(-1),
    });
    rule.end = RuleEnd::Count(10);
    assert_eq!(rule.clone(), rule);
    assert_ne!(rule, RecurrenceRule::every(Frequency::Monthly, 1));
}
