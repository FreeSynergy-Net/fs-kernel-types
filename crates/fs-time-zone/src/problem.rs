//! `ZoneProblem`: why a zone could not be made or a time not converted.
//!
//! Pattern: Value Object - a code with its parameters, never a sentence (ADR 0057).

use fs_kernel_types::TimeZoneName;

/// A failed zone call.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ZoneProblem {
    /// This source does not exist on this platform (the system tz database on wasm).
    NotOnThisPlatform,
    /// The source has no readable tz database (or no readable version).
    NoDatabase,
    /// The source does not know this zone.
    UnknownZone(TimeZoneName),
    /// The time is outside what the zone arithmetic can hold.
    OutOfRange,
}

impl ZoneProblem {
    /// The code (`zone.not-on-this-platform` ...).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotOnThisPlatform => "zone.not-on-this-platform",
            Self::NoDatabase => "zone.no-database",
            Self::UnknownZone(_) => "zone.unknown",
            Self::OutOfRange => "zone.out-of-range",
        }
    }
}

impl std::fmt::Display for ZoneProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for ZoneProblem {}
