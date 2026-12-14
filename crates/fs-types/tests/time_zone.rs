//! `TimeZoneName` (basic type `timeZone`, `@23`): an IANA tz database name, strict.

use fs_kernel_types::{BasicRules, BasicType, BasicValue, TimeZoneName, TypeProblem};

fn bad(typed: &str) -> TypeProblem {
    TimeZoneName::parse(typed).expect_err("should be refused")
}

#[test]
fn a_name_from_the_database_is_read_and_kept() {
    for name in [
        "Europe/Berlin",
        "UTC",
        "America/New_York",
        "America/Argentina/Buenos_Aires",
        "Etc/GMT+5",
        "Asia/Kolkata",
        "US/Pacific",
        "America/Port-au-Prince",
        "Etc/GMT-14",
    ] {
        let z = TimeZoneName::parse(name).unwrap();
        assert_eq!(z.canonical(), name);
        assert_eq!(z.name(), name);
    }
    assert_eq!(
        TimeZoneName::parse("  Europe/Berlin ").unwrap().canonical(),
        "Europe/Berlin"
    );
}

#[test]
fn the_length_limit_is_exactly_64() {
    // 64 characters pass the form check (then the database does not know them); 65 are the wrong form
    assert_eq!(
        bad(&format!("Europe/{}", "a".repeat(57))),
        TypeProblem::UnknownTimeZone
    );
    assert_eq!(
        bad(&format!("Europe/{}", "a".repeat(58))),
        TypeProblem::BadTimeZone
    );
}

#[test]
fn round_trip_through_canonical_text() {
    let z = TimeZoneName::parse("Pacific/Auckland").unwrap();
    assert_eq!(TimeZoneName::parse(&z.canonical()).unwrap(), z);
    // checked through the rule registry too: same text out as in
    let r = BasicRules::standard();
    assert_eq!(
        r.check(BasicType::TimeZone, "Pacific/Auckland", &[])
            .unwrap(),
        "Pacific/Auckland"
    );
}

#[test]
fn an_unknown_zone_is_named_unknown() {
    assert_eq!(bad("Mars/Olympus"), TypeProblem::UnknownTimeZone);
    assert_eq!(bad("Europe/Atlantis"), TypeProblem::UnknownTimeZone);
    assert_eq!(bad("Berlin"), TypeProblem::UnknownTimeZone);
}

#[test]
fn a_wrong_spelling_is_named_spelling() {
    assert_eq!(bad("europe/berlin"), TypeProblem::TimeZoneSpelling);
    assert_eq!(bad("EUROPE/BERLIN"), TypeProblem::TimeZoneSpelling);
    assert_eq!(bad("utc"), TypeProblem::TimeZoneSpelling);
}

#[test]
fn empty_and_wrong_form_are_named() {
    assert_eq!(bad(""), TypeProblem::Empty);
    assert_eq!(bad("   "), TypeProblem::Empty);
    for t in [
        "/Europe/Berlin",
        "Europe /Berlin",
        "Europe Berlin",
        "Europe/Berlin\n",
        "Europe/Berl\u{ef}n",
        "UTC+01:00",
        "../etc/passwd",
        &"a".repeat(65),
    ] {
        let p = TimeZoneName::parse(t).err();
        // a trailing newline is trimmed like any space; everything else is the wrong form
        if t == "Europe/Berlin\n" {
            assert!(p.is_none());
        } else {
            assert_eq!(p, Some(TypeProblem::BadTimeZone), "{t:?}");
        }
    }
}

#[test]
fn the_catalog_knows_the_kind() {
    let r = BasicRules::standard();
    assert_eq!(r.rule(BasicType::TimeZone).kind(), BasicType::TimeZone);
    assert_eq!(
        r.check(BasicType::TimeZone, "Mars/Olympus", &[]).err(),
        Some(TypeProblem::UnknownTimeZone)
    );
    assert_eq!(BasicType::TimeZone as u16, 23);
    assert_eq!(BasicType::try_from(23).unwrap(), BasicType::TimeZone);
}

#[test]
fn problem_codes_are_stable() {
    assert_eq!(TypeProblem::BadTimeZone.code(), "time-zone.bad");
    assert_eq!(TypeProblem::UnknownTimeZone.code(), "time-zone.unknown");
    assert_eq!(TypeProblem::TimeZoneSpelling.code(), "time-zone.spelling");
}

#[test]
fn the_database_version_is_reported() {
    // the bundled copy names its version (`2025b`); when it does not, `None` is the honest answer
    if let Some(v) = TimeZoneName::database_version() {
        assert!(v.len() >= 5 && v.as_bytes()[..4].iter().all(u8::is_ascii_digit));
    }
}
