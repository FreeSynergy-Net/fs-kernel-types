//! Pattern: Value object kit rows – `Reference::parse` normalises (RFC 3986 6.2.2.1 and 6.2.2.2) so two spellings
//! of one id are one value.

use fs_kernel_types::{BasicValue, Reference, TypeProblem};
use std::collections::HashSet;

fn norm(typed: &str) -> String {
    Reference::parse(typed).expect("a reference").canonical()
}

#[test]
fn upper_case_scheme_nid_host_and_uuid_become_lower_case() {
    assert_eq!(
        norm("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000"),
        "urn:uuid:ab0e8400-e29b-41d4-a716-446655440000"
    );
    assert_eq!(norm("URN:Example:Name"), "urn:example:Name");
    assert_eq!(norm("HTTPS://Example.ORG/Path"), "https://example.org/Path");
    assert_eq!(
        norm("https://Us:Pw@EXAMPLE.org:8080/a"),
        "https://Us:Pw@example.org:8080/a"
    );
}

#[test]
fn percent_codes_get_upper_case_hex_and_unreserved_are_decoded() {
    assert_eq!(
        norm("https://example.org/a%2fb%7e%41"),
        "https://example.org/a%2Fb~A"
    );
}

#[test]
fn two_spellings_are_equal_and_hash_equal() {
    let a = Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000").unwrap();
    let b = Reference::parse("urn:uuid:ab0e8400-e29b-41d4-a716-446655440000").unwrap();
    assert_eq!(a, b);
    assert_eq!(HashSet::from([a]).len(), HashSet::from([b.clone()]).len());
    assert!(
        HashSet::from([b.clone()])
            .contains(&Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000").unwrap())
    );
}

#[test]
fn a_different_uuid_is_not_equal_whatever_the_spelling() {
    let a = Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440000").unwrap();
    let other = Reference::parse("urn:uuid:ab0e8400-e29b-41d4-a716-446655440001").unwrap();
    assert_ne!(a, other);
    assert_ne!(
        a,
        Reference::parse("URN:UUID:AB0E8400-E29B-41D4-A716-446655440001").unwrap()
    );
}

#[test]
fn normal_form_is_unchanged_by_parsing_again() {
    for t in [
        "urn:uuid:ab0e8400-e29b-41d4-a716-446655440000",
        "https://example.org/a%2Fb",
        "mailto:A@b.org",
    ] {
        assert_eq!(norm(&norm(t)), norm(t));
    }
    assert_eq!(
        norm("https://example.org/a%2Fb"),
        "https://example.org/a%2Fb"
    );
}

#[test]
fn a_mixed_case_path_is_not_changed() {
    assert_eq!(
        norm("https://example.org/Some/Mixed/../Path?Q=A#Frag"),
        "https://example.org/Some/Mixed/../Path?Q=A#Frag"
    );
    assert_eq!(norm("mailto:Mixed@Case.org"), "mailto:Mixed@Case.org");
}

#[test]
fn a_non_iri_is_refused_as_before() {
    assert_eq!(Reference::parse("").unwrap_err(), TypeProblem::Empty);
    assert_eq!(
        Reference::parse("no scheme").unwrap_err(),
        TypeProblem::BadUri
    );
    assert_eq!(
        Reference::parse("/relative").unwrap_err(),
        TypeProblem::NotAbsolute
    );
    assert_eq!(Reference::parse("x:").unwrap_err(), TypeProblem::BadUri);
}
