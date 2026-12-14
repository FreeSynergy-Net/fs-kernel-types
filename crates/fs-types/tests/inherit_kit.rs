//! The shared check over the resolution of kind sheets: green on ours, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each implementor of `PublishedKinds`).
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::inheritance::{InheritRule, run};
use fs_kernel_types::{BaseKinds, KindName, PublishedKinds, TypeDescription, TypeRegistry};

#[test]
fn the_base_kinds_are_green() {
    assert_eq!(run(&BaseKinds), vec![]);
}

#[test]
fn an_empty_registry_is_green() {
    assert_eq!(run(&TypeRegistry::new()), vec![]);
}

/// A published set that knows every name: K3 must go red, because "a parent nobody knows" is no longer true.
struct KnowsEverything(TypeDescription);

impl PublishedKinds for KnowsEverything {
    fn kind(&self, _name: &KindName) -> Option<&TypeDescription> {
        Some(&self.0)
    }
}

#[test]
fn the_check_can_go_red() {
    let any = TypeDescription::new("Anything", "fs-test", "Test", "t");
    let faults = run(&KnowsEverything(any));
    assert!(
        faults.iter().any(|f| f.rule == InheritRule::UnknownParent),
        "{faults:?}"
    );
}
