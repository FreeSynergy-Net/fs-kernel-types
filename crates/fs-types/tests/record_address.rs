//! The record address: one canonical spelling, no port, `local` resolved before it leaves the device.

use fs_kernel_types::{
    AddressSite, BasicValue, CheckedName, ProviderName, RecordAddress, Reference, TypeProblem,
};

fn address(id: &str) -> RecordAddress {
    RecordAddress::new(
        AddressSite::local(),
        ProviderName::parse("net.example.place").unwrap(),
        Reference::parse(id).unwrap(),
    )
}

#[test]
fn an_id_with_hash_ampersand_and_question_mark_round_trips() {
    let a = address("https://example.org/p?x=1&y=2#frag");
    let written = a.to_string();
    assert_eq!(
        written,
        "freesynergy://local/net.example.place?id=https://example.org/p%3Fx%3D1%26y%3D2%23frag"
    );
    assert_eq!(RecordAddress::parse(&written), Ok(a));
}

#[test]
fn the_site_has_one_spelling() {
    assert_eq!(
        AddressSite::parse("Example.ORG").unwrap().as_str(),
        "example.org"
    );
    assert_eq!(
        AddressSite::parse("bücher.example").unwrap().as_str(),
        "xn--bcher-kva.example"
    );
    for bad in ["a@b.org", "b.org:80", "b.org/x", "b.org.", "a..b"] {
        assert!(AddressSite::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn another_shape_is_refused() {
    assert_eq!(
        RecordAddress::parse("https://local/m?id=urn:a"),
        Err(TypeProblem::UnsafeScheme)
    );
    for bad in [
        "freesynergy://local:80/m?id=urn:a",
        "freesynergy://u@local/m?id=urn:a",
        "freesynergy://local/m/x?id=urn:a",
        "freesynergy://local/m?id=urn:a&b=1",
        "freesynergy://local/m?id=urn:a#f",
        "freesynergy://local/m?id=urn:a%2",
        "freesynergy://local/m",
    ] {
        assert_eq!(RecordAddress::parse(bad), Err(TypeProblem::BadUri), "{bad}");
    }
}

#[test]
fn local_is_replaced_by_the_device_site_and_a_named_site_stays() {
    let home = AddressSite::parse("home.example").unwrap();
    let there = address("urn:a").on(&home);
    assert_eq!(there.site(), &home);
    assert_eq!(
        there
            .clone()
            .on(&AddressSite::parse("other.example").unwrap()),
        there
    );
}
