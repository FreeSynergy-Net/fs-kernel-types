//! N1: RFC 6838 section 4.2 `restricted-name = 1*127 chars` for the type and again for the subtype.
//!
//! Pattern: Specification (boundary rows of `MediaTypeName::parse`; the crate `mediatype` 0.23 holds the limit, these rows keep it).

use fs_kernel_types::{BasicValue, MediaTypeName, TypeProblem};

const LIMIT: usize = 127;

fn name(first: usize, second: usize) -> String {
    format!("{}/{}", "a".repeat(first), "b".repeat(second))
}

#[test]
fn a_type_and_a_subtype_of_127_characters_are_accepted() {
    for typed in [name(LIMIT, 1), name(1, LIMIT), name(LIMIT, LIMIT)] {
        assert_eq!(MediaTypeName::parse(&typed).unwrap().as_str(), typed);
    }
}

#[test]
fn a_type_or_a_subtype_of_128_characters_is_refused() {
    for typed in [
        name(LIMIT + 1, 1),
        name(1, LIMIT + 1),
        name(LIMIT + 1, LIMIT + 1),
    ] {
        assert_eq!(MediaTypeName::parse(&typed), Err(TypeProblem::BadMediaType));
    }
}
