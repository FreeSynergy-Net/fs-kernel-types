#![cfg(feature = "check-cases")]
//! The oracle: runs the shared accept/refuse cases (`check-cases/`, feature `check-cases`) against the checkers of this crate.
//! A case that fails here is a wrong case. Run: `cargo test --features check-cases --test shared_cases`.

use fs_kernel_types::{
    BasicValue, Date, DateTime, Decimal, GeoPoint, Gtin, Language, MediaTypeName, TimeZoneName,
    UnitRef,
};
use fs_kernel_types::{ContactValue, EmailAddress, PhoneNumber};

struct Case {
    input: String,
    locale: Option<String>,
    accept: bool,
    canonical: Option<String>,
    canonical_ascii: Option<String>,
    reason: Option<String>,
}

/// The refusal word: `Contact(MissingAt)` of the `TypeProblem` wrapper is the word `MissingAt`.
fn word(debug: &str) -> String {
    debug
        .strip_prefix("Contact(")
        .and_then(|r| r.strip_suffix(')'))
        .unwrap_or(debug)
        .to_owned()
}

fn load(name: &str) -> Vec<Case> {
    let text = fs_kernel_types::check_cases::of(name).expect("a case file of that name");
    let table: toml::Table = text.parse().unwrap();
    let get = |t: &toml::Table, k: &str| t.get(k).and_then(|v| v.as_str()).map(str::to_owned);
    table["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let c = c.as_table().unwrap();
            Case {
                input: get(c, "input").unwrap(),
                locale: get(c, "locale"),
                accept: get(c, "verdict").unwrap() == "accept",
                canonical: get(c, "canonical"),
                canonical_ascii: get(c, "canonical_ascii"),
                reason: get(c, "reason"),
            }
        })
        .collect()
}

#[test]
fn email_cases() {
    for c in load("email") {
        match <EmailAddress as BasicValue>::parse(&c.input) {
            Ok(v) => {
                assert!(c.accept, "accepted but the case refuses: {:?}", c.input);
                // Bridge: the old trait must give the same answer until ContactValue is removed.
                assert_eq!(
                    <EmailAddress as ContactValue>::check(&c.input),
                    Ok(()),
                    "{:?}",
                    c.input
                );
                assert_eq!(Some(v.as_str()), c.canonical.as_deref(), "{:?}", c.input);
                assert_eq!(
                    Some(v.ascii()),
                    c.canonical_ascii.as_deref(),
                    "{:?}",
                    c.input
                );
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "refused ({p:?}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(Some(word(&format!("{p:?}"))), c.reason, "{:?}", c.input);
            }
        }
    }
}

#[test]
fn phone_cases() {
    for c in load("phone") {
        let got = match &c.locale {
            Some(l) => PhoneNumber::parse_in(
                &c.input,
                &<Language as BasicValue>::parse(l)
                    .unwrap_or_else(|e| panic!("locale {l:?}: {e:?}")),
            )
            .map_err(fs_kernel_types::TypeProblem::from),
            None => <PhoneNumber as BasicValue>::parse(&c.input),
        };
        match got {
            Ok(v) => {
                assert!(c.accept, "accepted but the case refuses: {:?}", c.input);
                assert_eq!(Some(v.as_str()), c.canonical.as_deref(), "{:?}", c.input);
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "refused ({p:?}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(Some(word(&format!("{p:?}"))), c.reason, "{:?}", c.input);
            }
        }
    }
}

fn basic<T: BasicValue>(name: &str) {
    for c in load(name) {
        match T::parse(&c.input) {
            Ok(v) => {
                assert!(
                    c.accept,
                    "{name}: accepted but the case refuses: {:?}",
                    c.input
                );
                assert_eq!(Some(v.canonical()), c.canonical, "{name}: {:?}", c.input);
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "{name}: refused ({p:?}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(
                    Some(word(&format!("{p:?}"))),
                    c.reason,
                    "{name}: {:?}",
                    c.input
                );
            }
        }
    }
}

#[test]
fn date_cases() {
    basic::<Date>("date");
}
#[test]
fn datetime_cases() {
    basic::<DateTime>("datetime");
}
#[test]
fn zone_cases() {
    basic::<TimeZoneName>("zone");
}
#[test]
fn language_cases() {
    basic::<Language>("language");
}
#[test]
fn media_type_cases() {
    basic::<MediaTypeName>("media-type");
}

fn run_plain<V>(
    name: &str,
    parse: impl Fn(&str) -> Result<V, fs_kernel_types::TypeProblem>,
    show: impl Fn(&V) -> String,
) {
    for c in load(name) {
        match parse(&c.input) {
            Ok(v) => {
                assert!(
                    c.accept,
                    "{name}: accepted but the case refuses: {:?}",
                    c.input
                );
                assert_eq!(Some(show(&v)), c.canonical, "{name}: {:?}", c.input);
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "{name}: refused ({p:?}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(
                    Some(word(&format!("{p:?}"))),
                    c.reason,
                    "{name}: {:?}",
                    c.input
                );
            }
        }
    }
}

#[test]
fn decimal_cases() {
    run_plain("decimal", Decimal::parse, ToString::to_string);
}
#[test]
fn geo_cases() {
    run_plain("geo", GeoPoint::from_geo_uri, GeoPoint::to_geo_uri);
}

#[test]
fn unit_cases() {
    run_plain("unit", UnitRef::parse, UnitRef::canonical);
}

#[test]
fn gtin_cases() {
    basic::<Gtin>("gtin");
}
