//! `WorkflowName`: the name of a workflow, checked once.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, WORKFLOW_NAME_MAX, WorkflowName};

const GOOD: [&str; 6] = [
    "ff-and-tag",
    "object.create.direct",
    "object-create-direct",
    "step.land",
    "a",
    "step2.land-it",
];
const BAD: [&str; 16] = [
    "Upper", "ab.Cd", "Foo", "_x", "1abc", "-a", "a-", "a--b", "a..b", ".a", "a.", "a.-b", "a-.b",
    "a b", "a\u{7}b", "a_b",
];

#[test]
fn keeps_a_good_name_as_written() {
    for text in GOOD {
        let name = WorkflowName::parse(text).unwrap();
        assert_eq!((name.as_str(), name.to_string()), (text, text.to_owned()));
    }
}

#[test]
fn refuses_what_is_no_name() {
    assert_eq!(WorkflowName::parse(""), Err(TypeProblem::Empty));
    for text in BAD {
        assert_eq!(
            WorkflowName::parse(text),
            Err(TypeProblem::Character),
            "{text}"
        );
    }
    let long = "a".repeat(WORKFLOW_NAME_MAX + 1);
    assert_eq!(WorkflowName::parse(&long), Err(TypeProblem::TooLong));
    assert!(WorkflowName::parse(&"a".repeat(WORKFLOW_NAME_MAX)).is_ok());
}

#[cfg(feature = "conformance")]
#[test]
fn passes_the_check_of_checked_names() {
    use fs_kernel_types::contract_name::check_name;
    let bad: Vec<(&str, TypeProblem)> = BAD.iter().map(|t| (*t, TypeProblem::Character)).collect();
    assert_eq!(check_name::<WorkflowName>(&GOOD, &bad), []);
}
