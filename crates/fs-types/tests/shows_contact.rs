//! The check of `Shows` for the kinds every reader sees the same (e-mail, phone): green on ours, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::shows::{ShowRule, run_verbatim};
use fs_kernel_types::shows::{DisplayText, Presentation, ShowHow};
use fs_kernel_types::{BasicValue, EmailAddress, Language, PhoneNumber, Shows};

fn lang(tag: &str) -> Language {
    Language::parse(tag).unwrap()
}

fn languages() -> Vec<Language> {
    ["en", "de", "ar"].map(lang).to_vec()
}

fn parse<V: BasicValue>(texts: &[&str]) -> Vec<V> {
    texts.iter().map(|t| V::parse(t).unwrap()).collect()
}

fn emails() -> Vec<EmailAddress> {
    parse(&["ada@example.org", "bob@bücher.example", "cy@example.org"])
}

#[test]
fn email_is_green_and_shown_as_is() {
    let values = emails();
    assert_eq!(
        run_verbatim(&values, BasicValue::canonical, &languages()),
        Vec::new()
    );
    let shown = values[1].show(&ShowHow::neutral(lang("de")));
    assert_eq!(shown.text().as_str(), "bob@bücher.example");
    assert_eq!(shown.machine().as_str(), "bob@bücher.example");
    assert_eq!(shown.sort_key().as_str(), "bob@xn--bcher-kva.example");
}

#[test]
fn phone_is_green_grouped_and_stored_as_e164() {
    let values: Vec<PhoneNumber> = parse(&["+41 44 668 18 00", "+49 30 12345678"]);
    assert_eq!(
        run_verbatim(&values, BasicValue::canonical, &languages()),
        Vec::new()
    );
    let shown = values[1].show(&ShowHow::neutral(lang("de")));
    assert_eq!(shown.text().as_str(), "+49 30 12345678");
    assert_eq!(shown.machine().as_str(), "+493012345678");
    assert_eq!(shown.sort_key().as_str(), "+493012345678");
}

/// Red proof: an address shown with the reader's language breaks exactly the row of the verbatim kit.
struct Translated(EmailAddress);

impl Shows for Translated {
    fn show(&self, how: &ShowHow) -> Presentation {
        let real = self.0.show(how);
        Presentation::new(
            DisplayText::new(format!("{} {}", how.language().canonical(), real.text())),
            real.machine().clone(),
            real.sort_key().clone(),
        )
    }
}

#[test]
fn a_display_that_depends_on_the_reader_is_caught_by_the_verbatim_kit() {
    let values: Vec<Translated> = emails().into_iter().map(Translated).collect();
    let mut found: Vec<ShowRule> = run_verbatim(&values, |v| v.0.canonical(), &languages())
        .iter()
        .map(|f| f.rule)
        .collect();
    found.dedup();
    assert_eq!(found, [ShowRule::TextDependsOnReader]);
}

#[test]
fn values_not_ascending_are_caught_by_the_verbatim_kit() {
    let mut values = emails();
    values.reverse();
    assert!(
        run_verbatim(&values, BasicValue::canonical, &languages())
            .iter()
            .any(|f| f.rule == ShowRule::SortKeyOrder)
    );
}
