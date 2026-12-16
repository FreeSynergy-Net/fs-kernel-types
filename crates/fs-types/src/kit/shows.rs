//! The conformance check of [`Shows`]: what every showing value keeps, run by the test of each implementor.
//!
//! Pattern: Specification – one check, run by every implementor.

use std::sync::Arc;

use crate::shows::{DisplayText, Formats, NeutralFormats, ShowHow, ShowLength, Shows};
use crate::{BasicValue, Date, DateTime, Duration, Language, LocalDateTime, Time};

/// Which rule is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ShowRule {
    /// The display text or the accessible reading is empty.
    EmptyText,
    /// The machine form is not the canonical text of the value.
    MachineNotCanonical,
    /// The machine form or the sort key depends on the reader.
    ReaderInStoredForm,
    /// The sort keys do not order like the values (the samples are given ascending, each strictly after the last).
    SortKeyOrder,
    /// With [`NeutralFormats`] the display is not the canonical text (some literal or pattern sits in the value).
    NeutralNotCanonical,
    /// With [`NeutralFormats`] the display depends on the language (it differs without the port).
    LanguageWithoutFormats,
    /// With a recording [`Formats`] the display does not reach the port, or loses the language or the length.
    IgnoresFormats,
    /// Fewer than two languages were given, so the language rows say nothing.
    TooFewLanguages,
    /// [`run_verbatim`] only: the display text or the reading differs with the language, the length or the
    /// [`Formats`] of the reader.
    TextDependsOnReader,
}

/// Pattern: Value Object – one broken rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShowFault {
    /// The rule.
    pub rule: ShowRule,
    /// The place in the samples (0 for a rule about all of them).
    pub sample: usize,
}

/// Runs the rules of a kind that every reader sees the same (no locale data: e-mail address, phone number):
/// [`run`] without the three rows about [`Formats`], and instead the display must not depend on the reader. The
/// display itself is the implementor's own test. Empty answer = green.
#[must_use]
pub fn run_verbatim<V: Shows>(
    ascending: &[V],
    canonical: impl Fn(&V) -> String,
    languages: &[Language],
) -> Vec<ShowFault> {
    check(ascending, canonical, languages, Reader::Ignored)
}

/// Whether a kind's display goes through the [`Formats`] of the reader.
#[derive(Clone, Copy)]
enum Reader {
    Used,
    Ignored,
}

/// Runs the rules over `ascending`: values in strictly ascending order, `canonical` their canonical text (the
/// stored form), `languages` at least two. Empty answer = green.
#[must_use]
pub fn run<V: Shows>(
    ascending: &[V],
    canonical: impl Fn(&V) -> String,
    languages: &[Language],
) -> Vec<ShowFault> {
    check(ascending, canonical, languages, Reader::Used)
}

fn check<V: Shows>(
    ascending: &[V],
    canonical: impl Fn(&V) -> String,
    languages: &[Language],
    reader: Reader,
) -> Vec<ShowFault> {
    let mut faults = Vec::new();
    let mut fail = |rule, sample| faults.push(ShowFault { rule, sample });
    if languages.len() < 2 {
        fail(ShowRule::TooFewLanguages, 0);
        return faults;
    }
    let neutral =
        |lang: &Language, length| ShowHow::new(lang.clone(), length, Arc::new(NeutralFormats));
    let marked = |lang: &Language, length| ShowHow::new(lang.clone(), length, Arc::new(Marking));
    let mut keys = Vec::new();
    for (at, value) in ascending.iter().enumerate() {
        let want = canonical(value);
        let reference = value.show(&neutral(&languages[0], ShowLength::Short));
        for length in [ShowLength::Short, ShowLength::Long] {
            for lang in languages {
                let shown = value.show(&neutral(lang, length));
                if shown.text().as_str().is_empty() || shown.reading().as_str().is_empty() {
                    fail(ShowRule::EmptyText, at);
                }
                if shown.machine().as_str() != want {
                    fail(ShowRule::MachineNotCanonical, at);
                }
                if shown.machine() != reference.machine()
                    || shown.sort_key() != reference.sort_key()
                {
                    fail(ShowRule::ReaderInStoredForm, at);
                }
                match reader {
                    Reader::Used => {
                        if shown.text().as_str() != want {
                            fail(ShowRule::NeutralNotCanonical, at);
                        }
                        if shown.text() != reference.text() {
                            fail(ShowRule::LanguageWithoutFormats, at);
                        }
                    }
                    Reader::Ignored => {
                        if shown.text() != reference.text()
                            || shown.reading() != reference.reading()
                        {
                            fail(ShowRule::TextDependsOnReader, at);
                        }
                    }
                }
            }
        }
        // The recording formats: the language and the length must arrive, and the stored form must not change.
        let seen = |lang, length| value.show(&marked(lang, length));
        let (a, b) = (
            seen(&languages[0], ShowLength::Short),
            seen(&languages[1], ShowLength::Short),
        );
        let long = seen(&languages[0], ShowLength::Long);
        match reader {
            Reader::Used => {
                if a.text() == reference.text() || a.text() == b.text() || a.text() == long.text() {
                    fail(ShowRule::IgnoresFormats, at);
                }
            }
            Reader::Ignored => {
                if [&a, &b, &long]
                    .iter()
                    .any(|s| s.text() != reference.text() || s.reading() != reference.reading())
                {
                    fail(ShowRule::TextDependsOnReader, at);
                }
            }
        }
        if a.machine() != reference.machine() || a.sort_key() != reference.sort_key() {
            fail(ShowRule::ReaderInStoredForm, at);
        }
        keys.push(reference.sort_key().clone());
    }
    for at in 1..keys.len() {
        if keys[at - 1] >= keys[at] {
            fail(ShowRule::SortKeyOrder, at);
        }
    }
    faults
}

/// Pattern: Null Object (recording) – marks every answer with the method, language and length it was asked for.
struct Marking;

fn mark(kind: &str, lang: &Language, length: ShowLength, canonical: &str) -> DisplayText {
    DisplayText::new(format!(
        "{kind}|{lang}|{length:?}|{canonical}",
        lang = lang.canonical()
    ))
}

impl Formats for Marking {
    fn date(&self, v: &Date, length: ShowLength, lang: &Language) -> DisplayText {
        mark("date", lang, length, &v.canonical())
    }
    fn time(&self, v: &Time, length: ShowLength, lang: &Language) -> DisplayText {
        mark("time", lang, length, &v.canonical())
    }
    fn date_time(&self, v: &DateTime, length: ShowLength, lang: &Language) -> DisplayText {
        mark("date-time", lang, length, &v.canonical())
    }
    fn local_date_time(
        &self,
        v: &LocalDateTime,
        length: ShowLength,
        lang: &Language,
    ) -> DisplayText {
        mark("local-date-time", lang, length, &v.canonical())
    }
    fn duration(&self, v: &Duration, length: ShowLength, lang: &Language) -> DisplayText {
        mark("duration", lang, length, &v.canonical())
    }
}
