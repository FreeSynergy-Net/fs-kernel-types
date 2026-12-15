//! The shared check over `FieldStates`: green on two sorts' rules, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each sort).
#![cfg(feature = "conformance")]

mod field_states_support;

use field_states_support::{PermitLike, PersonLike, part};
use fs_kernel_types::kit::field_states::{FieldRule, FieldSample, run};
use fs_kernel_types::{FieldStateProblem, PartName, Sensitivity, TemplateRule};

fn person() -> FieldSample<String> {
    FieldSample {
        plain: part("name"),
        template_value: "T".into(),
        own_value: "O".into(),
        refused: None,
        sensitive: Some((part("phone"), "555".into())),
        unknown: part("late"),
    }
}

fn permit() -> FieldSample<u32> {
    FieldSample {
        plain: part("read"),
        template_value: 5,
        own_value: 3,
        refused: Some(9),
        sensitive: None,
        unknown: part("late"),
    }
}

#[test]
fn person_like_is_green() {
    assert_eq!(run(&PersonLike, &person()), []);
}

#[test]
fn permit_like_is_green() {
    assert_eq!(run(&PermitLike, &permit()), []);
}

/// A rule that admits anything fails F10 and F9: the check can go red.
struct Lax;
impl TemplateRule<u32> for Lax {
    fn admits_template(
        &self,
        _: &fs_kernel_types::KindName,
        _: &fs_kernel_types::KindName,
        _: &dyn fs_kernel_types::PublishedKinds,
    ) -> Result<(), FieldStateProblem> {
        Ok(())
    }
    fn admits_own(&self, _: &PartName, _: &u32, _: Option<&u32>) -> Result<(), FieldStateProblem> {
        Ok(())
    }
    fn sensitivity(&self, _: &PartName) -> Sensitivity {
        Sensitivity::Open
    }
}

#[test]
fn a_rule_that_refuses_nothing_goes_red() {
    let faults: Vec<_> = run(&Lax, &permit()).into_iter().map(|f| f.rule).collect();
    assert!(
        faults.contains(&FieldRule::RefusedOnWrite) && faults.contains(&FieldRule::UnfitHidden),
        "{faults:?}"
    );
}

/// A rule that calls the sensitive field open fails F5 and F11.
struct Open;
impl TemplateRule<String> for Open {
    fn admits_template(
        &self,
        c: &fs_kernel_types::KindName,
        t: &fs_kernel_types::KindName,
        k: &dyn fs_kernel_types::PublishedKinds,
    ) -> Result<(), FieldStateProblem> {
        PersonLike.admits_template(c, t, k)
    }
    fn admits_own(
        &self,
        _: &PartName,
        _: &String,
        _: Option<&String>,
    ) -> Result<(), FieldStateProblem> {
        Ok(())
    }
    fn sensitivity(&self, _: &PartName) -> Sensitivity {
        Sensitivity::Open
    }
}

#[test]
fn a_rule_without_sensitive_fields_goes_red() {
    let faults: Vec<_> = run(&Open, &person()).into_iter().map(|f| f.rule).collect();
    assert!(
        faults.contains(&FieldRule::SensitiveStartsEmpty),
        "{faults:?}"
    );
}
