//! `CalendarSpan`: a length of time in its computing form (moved down from fs-jscalendar as `Dur`, advisors 22.12.).
//!
//! Pattern: Value Object - nominal days and exact seconds kept apart, so one day stays a calendar day across DST (23 or 25 hours) while one
//! hour is exactly 3600 seconds. [`Duration`] is the lexical RFC 8984 value as written; this is the form to compute with
//! ([`Duration::span`] and [`CalendarSpan::to_duration`] go between the two). Adding a span to a local time in a zone stays in the calendar
//! crate (it needs the time zone database). Fields are private (§7a.7).

use std::fmt::Write as _;

use crate::{BasicValue as _, Duration, TypeProblem};

/// Longest span accepted: about 10 000 years of days plus as much in seconds. Anything longer is a mistake or an attack.
const MAX_DAYS: i64 = 3_650_000;

/// A length of time: nominal days (weeks included) and exact seconds. Signed: a negative span counts backwards (an alert before the start).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CalendarSpan {
    days: i64,
    secs: i64,
}

impl CalendarSpan {
    /// A span of `days` calendar days and `secs` exact seconds.
    ///
    /// # Errors
    /// [`TypeProblem::OutOfRange`] when either part is longer than about 10 000 years.
    pub fn new(days: i64, secs: i64) -> Result<Self, TypeProblem> {
        if days.unsigned_abs() > MAX_DAYS.unsigned_abs()
            || secs.unsigned_abs() > MAX_DAYS.unsigned_abs() * 86_400
        {
            return Err(TypeProblem::OutOfRange);
        }
        Ok(Self { days, secs })
    }

    /// The nominal days (weeks included): a calendar day, 23 or 25 hours across DST.
    #[must_use]
    pub fn days(&self) -> i64 {
        self.days
    }

    /// The exact seconds.
    #[must_use]
    pub fn secs(&self) -> i64 {
        self.secs
    }

    /// An upper bound of the length in seconds (a day counted as 25 hours), for a bound that must not be too small.
    #[must_use]
    pub fn max_secs(&self) -> i64 {
        self.days * 25 * 3600 + self.secs
    }

    /// The lexical [`Duration`] of this span (`P1DT2H30M`). A negative span has none: a [`Duration`] is unsigned.
    ///
    /// # Errors
    /// [`TypeProblem::BadDuration`] for a negative span.
    pub fn to_duration(&self) -> Result<Duration, TypeProblem> {
        if self.days < 0 || self.secs < 0 {
            return Err(TypeProblem::BadDuration);
        }
        let (h, m, s) = (self.secs / 3600, self.secs % 3600 / 60, self.secs % 60);
        let mut text = String::from("P");
        if self.days > 0 {
            let _ = write!(text, "{}D", self.days);
        }
        if self.secs > 0 {
            text.push('T');
            for (n, unit) in [(h, 'H'), (m, 'M'), (s, 'S')] {
                if n > 0 {
                    let _ = write!(text, "{n}{unit}");
                }
            }
        }
        if text == "P" {
            text.push_str("T0S");
        }
        Duration::parse(&text)
    }
}

impl Duration {
    /// The computing form of this duration: weeks and days become nominal days, hours, minutes and seconds exact seconds.
    ///
    /// # Errors
    /// [`TypeProblem::BadDuration`] when the duration has a fraction of a second (a span counts whole seconds);
    /// [`TypeProblem::OutOfRange`] when it is longer than about 10 000 years.
    pub fn span(&self) -> Result<CalendarSpan, TypeProblem> {
        if self.fraction().is_some() {
            return Err(TypeProblem::BadDuration);
        }
        let big = |v: u64| i64::try_from(v).map_err(|_| TypeProblem::OutOfRange);
        let days = big(self.weeks().unwrap_or(0))?
            .checked_mul(7)
            .and_then(|w| w.checked_add(big(self.days().unwrap_or(0)).ok()?))
            .ok_or(TypeProblem::OutOfRange)?;
        let secs = big(self.hours().unwrap_or(0))?
            .checked_mul(3600)
            .and_then(|h| h.checked_add(big(self.minutes().unwrap_or(0)).ok()?.checked_mul(60)?))
            .and_then(|hm| hm.checked_add(big(self.seconds().unwrap_or(0)).ok()?))
            .ok_or(TypeProblem::OutOfRange)?;
        CalendarSpan::new(days, secs)
    }
}
