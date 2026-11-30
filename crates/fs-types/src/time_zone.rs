//! `TimeZoneName`: an IANA time zone name, checked against the tz database.
//!
//! Pattern: Value object, Template method (`BasicValue`), Adapter over a free crate (`jiff-tzdb`) - the same
//! database and the same crate that `fs-jscalendar` uses for zone rules (ADR 0026), so there is no second zone list.
//!
//! The standard is the IANA Time Zone Database (RFC 6557): a zone is named by its identifier, e.g. `Europe/Berlin`,
//! `America/New_York`, `UTC`. One type for every program and module (calendars, planning, things, settings).
//! Strict: the name must exist in the database and be written exactly as the database writes it (the lookup of
//! `jiff-tzdb` ignores case; we do not, so equal zones have equal text). Link names of the database (`US/Pacific`,
//! `Asia/Calcutta`) are valid and kept as written: mapping them to a "main" name is a decision of the database, not
//! ours. Standard for the JSCalendar `timeZone` property: RFC 8984 section 4.7.1 (an IANA name or a custom zone).
//! This type is the IANA half and says "exists"; [`crate::Zone`] checks the form only and also holds a custom zone
//! (`/...`, section 4.7.2): take `TimeZoneName` for a setting or a field the person picks, `Zone` for what a JSCalendar
//! object carries. Leading and trailing white space is trimmed (like `Color` and `Time`). Mind the sign of the
//! `Etc/GMT` zones: they follow POSIX, so `Etc/GMT+1` is UTC-01, one hour BEHIND UTC. The database is the bundled copy
//! of `jiff-tzdb`; `fs-jscalendar` may prefer the system copy, so a very new zone can differ between the two.

use crate::types_capnp::BasicType;

use crate::{BasicValue, TypeProblem};

/// Longest name we read (the longest one in the database has 32 characters).
const MAX_LEN: usize = 64;

/// An IANA time zone name that exists in the tz database.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TimeZoneName {
    name: &'static str,
}

impl TimeZoneName {
    /// The name as the database writes it.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The version of the bundled tz database (`2024b`), when the bundled copy knows it.
    #[must_use]
    pub fn database_version() -> Option<&'static str> {
        jiff_tzdb::VERSION
    }
}

impl BasicValue for TimeZoneName {
    const KIND: BasicType = BasicType::TimeZone;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if t.len() > MAX_LEN
            || t.starts_with('/')
            || !t
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'+'))
        {
            return Err(TypeProblem::BadTimeZone);
        }
        match jiff_tzdb::get(t) {
            None => Err(TypeProblem::UnknownTimeZone),
            // `get` ignores case: `europe/berlin` finds `Europe/Berlin`. We read the database's own spelling only.
            Some((name, _)) if name != t => Err(TypeProblem::TimeZoneSpelling),
            Some((name, _)) => Ok(Self { name }),
        }
    }

    fn canonical(&self) -> String {
        self.name.to_owned()
    }
}
