//! The shipped ISO 4217 list (`data/iso4217.toml`): a broken file turns these rows red, never the currency door silently shut.

use fs_kernel_types::UnitRef;

const SHIPPED: &str = include_str!("../data/iso4217.toml");

fn codes() -> Vec<String> {
    let table: toml::Table = SHIPPED.parse().expect("the shipped file is TOML");
    assert!(
        table
            .get("version")
            .and_then(toml::Value::as_str)
            .is_some_and(|v| !v.is_empty()),
        "the list names its version"
    );
    table["codes"]
        .as_array()
        .expect("`codes` is an array")
        .iter()
        .map(|c| c.as_str().expect("a code is text").to_owned())
        .collect()
}

#[test]
fn the_shipped_list_parses_and_every_code_has_the_form() {
    let codes = codes();
    assert!(
        codes.len() > 150,
        "the list is not cut short: {}",
        codes.len()
    );
    for c in &codes {
        assert!(
            c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase()),
            "{c}"
        );
    }
    let mut sorted = codes.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted, codes, "sorted, no duplicates");
}

#[test]
fn the_list_holds_the_kit_codes_and_the_door_takes_every_listed_code() {
    let codes = codes();
    for kit in ["EUR", "USD", "CHF", "GBP", "JPY", "XXX"] {
        assert!(codes.iter().any(|c| c == kit), "{kit} is listed");
    }
    for c in &codes {
        assert!(UnitRef::currency(c).is_ok(), "{c}");
    }
}

#[test]
fn withdrawn_codes_are_refused() {
    for gone in ["HRK", "SLL", "VEF", "BYR"] {
        assert!(UnitRef::currency(gone).is_err(), "{gone}");
    }
}
