//! The shared checks over the value kinds: green on ours, and able to go red.
//!
//! Pattern: Specification (the conformance checks run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_kernel_types::coded::{Coded, ErrorCode};
use fs_kernel_types::contract_name::check_name;
use fs_kernel_types::value_kind::{
    STANDARD_NAME_MAX, ValueKindCode, check_value_kind, check_value_kinds,
};
use fs_kernel_types::{
    BasicKind, BasicType, CheckedName, FieldDescription, PartName, StandardName, TypeDescription,
    TypeProblem, TypeRegistry, ValueKindName, WholeKind, Written,
};

fn name(text: &str) -> ValueKindName {
    ValueKindName::parse(text).unwrap()
}

fn field(name: &str, basic: BasicType) -> FieldDescription {
    FieldDescription::new(name, basic).label("thing.field")
}

fn person() -> TypeDescription {
    TypeDescription::new("Person", "fs-test", "RFC 9553 Card", "person")
        .field(field("email", BasicType::Email))
        .field(field("home", BasicType::Reference).target("Location"))
}

#[test]
fn the_names_keep_the_rules_of_a_checked_name() {
    let long = "a".repeat(STANDARD_NAME_MAX + 1);
    assert_eq!(
        check_name::<ValueKindName>(
            &["email", "multilineText", "Person", "A1"],
            &[
                ("unknown", TypeProblem::Character),
                ("person", TypeProblem::Character),
                ("A.b", TypeProblem::Character),
                (&long, TypeProblem::TooLong),
            ],
        ),
        []
    );
    assert_eq!(
        check_name::<PartName>(
            &["a", "dueDate", "a1"],
            &[
                ("A", TypeProblem::Character),
                ("a-b", TypeProblem::Character),
                (&long, TypeProblem::TooLong),
            ],
        ),
        []
    );
    assert_eq!(
        check_name::<StandardName>(
            &[
                "RFC 9553 Card",
                "https://www.w3.org/TR/activitystreams-core/"
            ],
            &[
                ("a\nb", TypeProblem::Character),
                (&long, TypeProblem::TooLong),
            ],
        ),
        []
    );
}

#[test]
fn leaves_wholes_and_the_registry_are_green() {
    let w = Written::new;
    let leaf = |basic| BasicKind::of(basic).unwrap();
    assert_eq!(
        check_value_kind(
            leaf(BasicType::Flag),
            &[(w("yes"), w("true"))],
            &[(w("maybe"), TypeProblem::BadFlag)],
        ),
        []
    );
    assert_eq!(check_value_kind(leaf(BasicType::Choice), &[], &[]), []);
    for &basic in BasicType::ALL {
        assert_eq!(check_value_kind(leaf(basic), &[], &[]), [], "{basic:?}");
    }
    let whole = WholeKind::of(&person()).unwrap();
    assert_eq!(check_value_kind(&whole, &[], &[]), []);
    let mut registry = TypeRegistry::new();
    registry.add(person()).unwrap();
    assert_eq!(
        check_value_kinds(&registry, &[name("Person")], &[name("Location")]),
        []
    );
}

#[test]
fn the_checks_can_go_red() {
    let w = Written::new;
    let codes =
        |faults: Vec<Coded<ValueKindCode>>| faults.iter().map(Coded::code).collect::<Vec<_>>();
    let flag = BasicKind::of(BasicType::Flag).unwrap();
    assert_eq!(
        codes(check_value_kind(
            flag,
            &[(w("yes"), w("yes"))],
            &[(w("no"), TypeProblem::BadFlag)],
        )),
        [ValueKindCode::GoodRefused, ValueKindCode::BadAccepted]
    );
    let twice = person().field(field("email", BasicType::Email));
    let whole = WholeKind::of(&twice).unwrap();
    assert_eq!(
        codes(check_value_kind(&whole, &[], &[])),
        [ValueKindCode::PartTwice]
    );
    assert_eq!(
        codes(check_value_kinds(
            &TypeRegistry::new(),
            &[name("Person")],
            &[name("email")],
        )),
        [ValueKindCode::NotFound, ValueKindCode::UnknownFound]
    );
    for &code in ValueKindCode::ALL {
        assert_ne!(code.as_str(), "");
    }
}
