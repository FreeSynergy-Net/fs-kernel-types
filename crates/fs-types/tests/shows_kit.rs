//! The check of `Shows`: green on ours, and able to go red (mutants: each broken implementor below is caught).
//!
//! Pattern: Specification (the conformance check run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::shows::{ShowRule, run};
use fs_kernel_types::shows::{
    DisplayText, MachineForm, Presentation, ShowHow, SortKey, shipped_languages,
};
use fs_kernel_types::{
    BasicValue, Date, DateTime, Duration, Formats, Language, LocalDateTime, NeutralFormats,
    PluralCategory, ShowLength, Shows, Time,
};
use std::sync::Arc;

fn lang(tag: &str) -> Language {
    Language::parse(tag).unwrap()
}

fn languages() -> Vec<Language> {
    ["en", "de", "ar"].map(lang).to_vec()
}

fn parse<V: BasicValue>(texts: &[&str]) -> Vec<V> {
    texts.iter().map(|t| V::parse(t).unwrap()).collect()
}

fn green<V: Shows + BasicValue>(values: &[V]) {
    assert_eq!(run(values, BasicValue::canonical, &languages()), Vec::new());
}

#[test]
fn date_is_green() {
    green(&parse::<Date>(&[
        "0001-01-01",
        "2026-03-04",
        "2026-12-16",
        "9999-12-31",
    ]));
}

#[test]
fn time_is_green_including_fractions() {
    green(&parse::<Time>(&[
        "00:00:00",
        "10:00:00.25",
        "10:00:00.5",
        "10:00:01",
        "23:59:59",
    ]));
}

#[test]
fn date_time_is_green_and_sorts_by_instant() {
    // Written in other offsets, ascending as instants (the text alone would sort them wrong).
    green(&parse::<DateTime>(&[
        "2026-12-16T10:00:00+02:00",
        "2026-12-16T09:00:00Z",
        "2026-12-16T09:30:00-05:00",
    ]));
}

#[test]
fn local_date_time_is_green() {
    green(&parse::<LocalDateTime>(&[
        "2026-12-16T09:00:00",
        "2026-12-16T09:00:01",
    ]));
}

#[test]
fn duration_is_green_and_sorts_by_length() {
    // `PT90M` is longer than `PT1H` and shorter than `P1D`, whatever the written units (text order would differ).
    green(&parse::<Duration>(&[
        "PT0.5S", "PT45S", "PT1H", "PT90M", "P1D", "P2W",
    ]));
}

#[test]
fn show_gives_all_four_parts() {
    let date = Date::parse("2026-12-16").unwrap();
    let shown = date.show(&ShowHow::neutral(lang("de")));
    assert_eq!(shown.text().as_str(), "2026-12-16");
    assert_eq!(shown.machine().as_str(), "2026-12-16");
    assert_eq!(shown.sort_key().as_str(), "2026-12-16");
    assert_eq!(shown.reading().as_str(), "2026-12-16");
}

/// A formats kind that knows German: proves the port is where the language enters, and the length too.
struct German;

impl Formats for German {
    fn date(&self, date: &Date, length: ShowLength, _l: &Language) -> DisplayText {
        match length {
            ShowLength::Short => DisplayText::new(format!(
                "{:02}.{:02}.{}",
                date.day(),
                date.month(),
                date.year()
            )),
            ShowLength::Long => DisplayText::new(format!(
                "{}. Monat {} {}",
                date.day(),
                date.month(),
                date.year()
            )),
        }
    }
    fn plural_category(&self, count: u64, _l: &Language) -> PluralCategory {
        if count == 1 {
            PluralCategory::One
        } else {
            PluralCategory::Other
        }
    }
}

#[test]
fn a_formats_kind_changes_display_but_not_the_stored_form() {
    let date = Date::parse("2026-12-16").unwrap();
    let how = ShowHow::new(lang("de"), ShowLength::Short, Arc::new(German));
    let short = date.show(&how);
    assert_eq!(short.text().as_str(), "16.12.2026");
    assert_eq!(short.machine().as_str(), "2026-12-16");
    assert_eq!(short.reading().as_str(), "16. Monat 12 2026");
    assert_eq!(date.show_long(&how).text().as_str(), "16. Monat 12 2026");
    assert_eq!(
        date.show_short(&how.with_length(ShowLength::Long))
            .text()
            .as_str(),
        "16.12.2026"
    );
}

#[test]
fn neutral_defaults_are_neutral() {
    let n = NeutralFormats;
    let d = Date::parse("2026-12-16").unwrap(); // a Wednesday
    assert_eq!(
        n.month_name(&d, ShowLength::Long, &lang("de")).as_str(),
        "12"
    );
    assert_eq!(
        n.weekday_name(&d, ShowLength::Long, &lang("de")).as_str(),
        "3"
    );
    assert_eq!(n.decimal_separator(&lang("de")).mark(), '.');
    assert_eq!(n.plural_category(1, &lang("en")), PluralCategory::Other);
}

#[test]
fn shipped_languages_are_data_and_parse() {
    let data = include_str!("../data/shows.toml");
    let shipped = shipped_languages();
    assert!(shipped.len() >= 2);
    // No block of the data is lost or changed on the way: each tag is there, written canonically, once.
    let written: Vec<&str> = data
        .lines()
        .filter_map(|l| l.strip_prefix("tag = \""))
        .map(|l| l.trim_end_matches('"'))
        .collect();
    assert_eq!(written.len(), data.matches("\n[[language]]").count());
    let read: Vec<String> = shipped.iter().map(BasicValue::canonical).collect();
    assert_eq!(read, written);
    let unique: std::collections::BTreeSet<_> = read.iter().collect();
    assert_eq!(unique.len(), read.len(), "a language is listed twice");
}

// ---- Mutants: each implementor below breaks ONE rule and must be caught by exactly that row. ----

fn dates() -> Vec<Date> {
    parse(&["2026-01-01", "2026-06-01", "2026-12-16"])
}

fn rules<V: Shows>(values: &[V], canonical: impl Fn(&V) -> String) -> Vec<ShowRule> {
    let mut found: Vec<ShowRule> = run(values, canonical, &languages())
        .iter()
        .map(|f| f.rule)
        .collect();
    found.dedup();
    found
}

/// Wraps a date and breaks one rule by `how`.
#[derive(Clone, Copy)]
enum Break {
    SortIgnoresValue,
    MachineIsDisplay,
    SortHasLanguage,
    HardCodedGerman,
    IgnoresFormats,
    EmptyReading,
}

struct Mutant(Date, Break);

impl Shows for Mutant {
    fn show(&self, how: &ShowHow) -> Presentation {
        let canonical = self.0.canonical();
        let real = self.0.show(how);
        let (text, machine, sort) = (
            real.text().clone(),
            real.machine().clone(),
            real.sort_key().clone(),
        );
        match self.1 {
            Break::SortIgnoresValue => Presentation::new(text, machine, SortKey::new("same")),
            Break::MachineIsDisplay => {
                Presentation::new(text.clone(), MachineForm::new(text.as_str()), sort)
            }
            Break::SortHasLanguage => Presentation::new(
                text,
                machine,
                SortKey::new(format!("{}{}", sort, how.language().canonical())),
            ),
            Break::HardCodedGerman => Presentation::new(
                DisplayText::new(format!("{}.{}.", self.0.day(), self.0.month())),
                machine,
                sort,
            ),
            Break::IgnoresFormats => Presentation::new(DisplayText::new(canonical), machine, sort),
            Break::EmptyReading => Presentation::new(text, machine, sort)
                .with_reading(fs_kernel_types::Reading::new("")),
        }
    }
}

fn mutants(kind: Break) -> Vec<Mutant> {
    dates().into_iter().map(|d| Mutant(d, kind)).collect()
}

fn canonical_of(m: &Mutant) -> String {
    m.0.canonical()
}

#[test]
fn a_sort_key_that_ignores_the_value_is_caught() {
    assert!(
        rules(&mutants(Break::SortIgnoresValue), canonical_of).contains(&ShowRule::SortKeyOrder)
    );
}

#[test]
fn a_machine_form_that_is_the_display_is_caught() {
    // The kit's recording formats make the display differ from the canonical text, so the stored form moves.
    assert!(
        rules(&mutants(Break::MachineIsDisplay), canonical_of)
            .contains(&ShowRule::ReaderInStoredForm)
    );
}

#[test]
fn a_sort_key_that_holds_the_language_is_caught() {
    assert!(
        rules(&mutants(Break::SortHasLanguage), canonical_of)
            .contains(&ShowRule::ReaderInStoredForm)
    );
}

#[test]
fn a_hard_coded_display_is_caught() {
    let found = rules(&mutants(Break::HardCodedGerman), canonical_of);
    assert!(found.contains(&ShowRule::NeutralNotCanonical));
    assert!(found.contains(&ShowRule::IgnoresFormats));
}

#[test]
fn a_display_that_skips_the_port_is_caught() {
    assert!(
        rules(&mutants(Break::IgnoresFormats), canonical_of).contains(&ShowRule::IgnoresFormats)
    );
}

#[test]
fn an_empty_reading_is_caught() {
    assert!(rules(&mutants(Break::EmptyReading), canonical_of).contains(&ShowRule::EmptyText));
}

#[test]
fn a_wrong_canonical_is_caught() {
    assert!(rules(&dates(), |_| "x".to_owned()).contains(&ShowRule::MachineNotCanonical));
}

#[test]
fn values_not_ascending_are_caught() {
    let mut values = dates();
    values.reverse();
    assert!(rules(&values, BasicValue::canonical).contains(&ShowRule::SortKeyOrder));
}

#[test]
fn one_language_says_nothing_and_is_a_fault() {
    let found = run(&dates(), BasicValue::canonical, &[lang("en")]);
    assert_eq!(found[0].rule, ShowRule::TooFewLanguages);
}
