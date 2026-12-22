//! Pattern: Specification by example (the alert moved down from fs-jscalendar keeps its shape: Copy trigger, offset relative to the end).

use fs_kernel_types::{Alert, AlertAction, AlertBase, Trigger};

#[test]
fn an_offset_relative_to_the_end_keeps_its_form_and_the_trigger_stays_copy() {
    let trigger = Trigger::Offset {
        seconds: -3600,
        relative_to: AlertBase::End,
    };
    let copy = trigger; // Copy: the public shape of fs-jscalendar
    let a = Alert::new("due", trigger, AlertAction::Display);
    assert_eq!(a.clone(), a);
    assert_eq!(a.trigger, copy);
    assert_ne!(AlertBase::Start, AlertBase::End);
}
