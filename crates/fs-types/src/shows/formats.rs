//! [`Formats`]: the port to the locale rules (CLDR) of a reader.
//!
//! Pattern: Strategy (port) – one interface; its standard kind is ONE adapter over ICU4X with compiled data for the
//! shipped languages (`fs-lib-icu`, the crate's `data/shows.toml` lists them). Every method has a default that
//! answers the canonical text, so a kind that knows only some of them (or none: [`super::NeutralFormats`]) works.

use super::{DecimalSeparator, DisplayText, PluralCategory, ShowLength};
use crate::{BasicValue, Date, DateTime, Duration, Language, LocalDateTime, Time};

/// Pattern: Strategy (port) – what a locale knows about showing dates, times, durations and numbers. The reader's
/// own overrides (12/24 h, first weekday, date order) are the adapter's to apply; objects never read settings.
pub trait Formats: Send + Sync {
    /// A calendar date: short `12.03.26`, long `12. March 2026`. Default: the ISO text.
    fn date(&self, date: &Date, _length: ShowLength, _language: &Language) -> DisplayText {
        DisplayText::new(date.canonical())
    }

    /// A time of day. Default: the canonical text.
    fn time(&self, time: &Time, _length: ShowLength, _language: &Language) -> DisplayText {
        DisplayText::new(time.canonical())
    }

    /// An instant with its offset. Default: the RFC 3339 text.
    fn date_time(&self, at: &DateTime, _length: ShowLength, _language: &Language) -> DisplayText {
        DisplayText::new(at.canonical())
    }

    /// A wall-clock date-time without zone. Default: the RFC 8984 text.
    fn local_date_time(
        &self,
        at: &LocalDateTime,
        _length: ShowLength,
        _language: &Language,
    ) -> DisplayText {
        DisplayText::new(at.canonical())
    }

    /// A span of time, with the unit words and plurals of the language. Default: the RFC 8984 text.
    fn duration(&self, span: &Duration, _length: ShowLength, _language: &Language) -> DisplayText {
        DisplayText::new(span.canonical())
    }

    /// The name of the month of `date` (`March`, `März`; short: `Mar`). Default: the month number, two digits.
    fn month_name(&self, date: &Date, _length: ShowLength, _language: &Language) -> DisplayText {
        DisplayText::new(format!("{:02}", date.month()))
    }

    /// The name of the weekday of `date`. Default: the ISO number, 1 (Monday) to 7 (Sunday).
    fn weekday_name(&self, date: &Date, _length: ShowLength, _language: &Language) -> DisplayText {
        let day = chrono::Datelike::weekday(&date.as_naive()).number_from_monday();
        DisplayText::new(day.to_string())
    }

    /// The mark between whole and fraction digits. Default: the point.
    fn decimal_separator(&self, _language: &Language) -> DecimalSeparator {
        DecimalSeparator::point()
    }

    /// The plural class of `count`. Default: `other`.
    fn plural_category(&self, _count: u64, _language: &Language) -> PluralCategory {
        PluralCategory::Other
    }
}
