//! Pattern: Arrange-Act-Assert (the one UTC zone: `utc()` and `iana("Etc/UTC")` answer alike; every UTC spelling answers `is_utc`).

use fs_kernel_types::{Zone, ZoneKind};

#[test]
fn utc_is_the_canonical_iana_name_and_equals_iana_etc_utc() {
    assert_eq!(Zone::utc(), Zone::iana("Etc/UTC").unwrap());
    assert_eq!(Zone::utc().id(), "Etc/UTC");
    assert_eq!(Zone::utc().kind(), ZoneKind::Iana);
}

#[test]
fn every_utc_spelling_answers_is_utc_and_other_zones_do_not() {
    for id in [
        "UTC",
        "Etc/UTC",
        "Zulu",
        "Etc/Zulu",
        "Z",
        "UCT",
        "Etc/UCT",
        "Universal",
        "Etc/Universal",
    ] {
        assert!(Zone::iana(id).unwrap().is_utc(), "{id}");
    }
    assert!(Zone::utc().is_utc());
    for id in ["Europe/Vienna", "GMT", "Etc/GMT"] {
        assert!(!Zone::iana(id).unwrap().is_utc(), "{id}");
    }
    assert!(!Zone::custom("/UTC").unwrap().is_utc());
}
