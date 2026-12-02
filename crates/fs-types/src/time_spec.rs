//! `TimeSpec` and `TimeSpan`: a point in time as an agreement states it, and a span from it to another.
//!
//! Pattern: Value object (a sum type over the types that exist: no new clock). The three ways an agreement names a
//! time are the three types we already have: an instant ([`DateTime`], RFC 3339), a calendar day ([`Date`]), and a
//! span of time counted from something else ([`Duration`], RFC 8984: "due in `P14D`"). Nothing here is a second date
//! or duration type; `TimeSpan` is the begin / end / due triple the offer and request contracts use.
//!
//! Text form of a `TimeSpec` (one string): starts with `P` is a duration, ten characters `YYYY-MM-DD` a date, else an
//! RFC 3339 date-time.

use std::cmp::Ordering;

use crate::{BasicValue, Date, DateTime, Duration, TypeProblem};

/// When something happens: at an instant, on a day, or after a span (counted from the event the contract names).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TimeSpec {
    /// At this instant.
    At(DateTime),
    /// On this day, any time.
    On(Date),
    /// This long after the start the contract names (a payment term of `P14D`).
    After(Duration),
}

impl TimeSpec {
    /// Read the text form.
    ///
    /// # Errors
    /// The problem of [`DateTime::parse`], [`Date::parse`] or [`Duration::parse`], by the form of the text.
    pub fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.starts_with('P') {
            Duration::parse(t).map(Self::After)
        } else if t.len() == 10 {
            Date::parse(t).map(Self::On)
        } else {
            DateTime::parse(t).map(Self::At)
        }
    }

    /// The text form.
    #[must_use]
    pub fn canonical(&self) -> String {
        match self {
            Self::At(v) => v.canonical(),
            Self::On(v) => v.canonical(),
            Self::After(v) => v.canonical(),
        }
    }

    /// The order of two specs of the same kind; `None` for different kinds (a day and an instant need a zone, a span
    /// needs a start, so no guess is made).
    #[must_use]
    pub fn order(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::At(a), Self::At(b)) => Some(a.as_chrono().cmp(&b.as_chrono())),
            (Self::On(a), Self::On(b)) => Some(a.cmp(b)),
            _ => None,
        }
    }
}

/// A span of time: when it begins, when it ends, when it is due; each may be left out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct TimeSpan {
    /// When it begins.
    pub begin: Option<TimeSpec>,
    /// When it ends.
    pub end: Option<TimeSpec>,
    /// When it is due (a return, a payment).
    pub due: Option<TimeSpec>,
}

impl TimeSpan {
    /// A span; `begin` must not lie after `end` when both are instants or both are days.
    ///
    /// # Errors
    /// [`TypeProblem::OutOfRange`] when the end is before the begin.
    pub fn new(
        begin: Option<TimeSpec>,
        end: Option<TimeSpec>,
        due: Option<TimeSpec>,
    ) -> Result<Self, TypeProblem> {
        if let (Some(b), Some(e)) = (&begin, &end)
            && b.order(e) == Some(Ordering::Greater)
        {
            return Err(TypeProblem::OutOfRange);
        }
        Ok(Self { begin, end, due })
    }
}
