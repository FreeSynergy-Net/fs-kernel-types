//! `Zone`: UTC or an IANA zone, converting wall-clock time to UTC and back.
//!
//! Pattern: Value Object - the conversion and the offset live here; the rules come from the [`ZoneSource`] that made
//! the zone. jiff does the DST arithmetic ("compatible" disambiguation).

use fs_kernel_types::{BasicValue, Date, LocalDateTime, TimeZoneName, Utc};
use jiff::Timestamp;
use jiff::civil::DateTime as Civil;
use jiff::tz::TimeZone;

use crate::{UtcOffset, ZoneProblem};

/// An IANA zone: its checked name and its rules.
#[derive(Clone, Debug)]
pub struct IanaZone {
    name: TimeZoneName,
    tz: TimeZone,
}

impl IanaZone {
    /// A zone from its name and the rules a source found for it.
    #[must_use]
    pub fn new(name: TimeZoneName, tz: TimeZone) -> Self {
        Self { name, tz }
    }

    /// The name of the zone.
    #[must_use]
    pub fn name(&self) -> &TimeZoneName {
        &self.name
    }
}

impl PartialEq for IanaZone {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
impl Eq for IanaZone {}

/// A zone: UTC or an IANA time zone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Coordinated Universal Time.
    Utc,
    /// An IANA time zone.
    Iana(IanaZone),
}

impl Zone {
    /// The IANA name; none for [`Zone::Utc`].
    #[must_use]
    pub fn iana_name(&self) -> Option<&TimeZoneName> {
        match self {
            Zone::Utc => None,
            Zone::Iana(z) => Some(z.name()),
        }
    }

    /// Local wall-clock time to UTC. Ambiguous (the clock goes back): the first occurrence (RFC 5545). Nonexistent
    /// (the clock jumps forward): the offset in force before the gap (jiff's "compatible").
    ///
    /// # Errors
    /// `OutOfRange` when the time is outside what the arithmetic holds.
    pub fn to_utc(&self, local: &LocalDateTime) -> Result<Utc, ZoneProblem> {
        let civil = civil_of(*local)?;
        let ts = match self {
            Zone::Utc => civil
                .to_zoned(TimeZone::UTC)
                .map_err(|_| ZoneProblem::OutOfRange)?
                .timestamp(),
            Zone::Iana(z) => {
                z.tz.to_ambiguous_timestamp(civil)
                    .compatible()
                    .map_err(|_| ZoneProblem::OutOfRange)?
            }
        };
        Ok(Utc::from_millis(ts.as_millisecond()))
    }

    /// UTC to the wall-clock time in this zone.
    ///
    /// # Errors
    /// `OutOfRange` when the instant is outside what the arithmetic holds.
    pub fn to_local(&self, utc: &Utc) -> Result<LocalDateTime, ZoneProblem> {
        let ts = Timestamp::from_millisecond(utc.millis()).map_err(|_| ZoneProblem::OutOfRange)?;
        let civil = self.tz().to_datetime(ts);
        local_of(civil)
    }

    /// The offset from UTC at an instant.
    ///
    /// # Errors
    /// `OutOfRange` when the instant is outside what the arithmetic holds.
    pub fn offset_at(&self, utc: &Utc) -> Result<UtcOffset, ZoneProblem> {
        let ts = Timestamp::from_millisecond(utc.millis()).map_err(|_| ZoneProblem::OutOfRange)?;
        Ok(UtcOffset::from_seconds(self.tz().to_offset(ts).seconds()))
    }

    fn tz(&self) -> TimeZone {
        match self {
            Zone::Utc => TimeZone::UTC,
            Zone::Iana(z) => z.tz.clone(),
        }
    }
}

fn civil_of(local: LocalDateTime) -> Result<Civil, ZoneProblem> {
    let date = local.date();
    let year = i16::try_from(date.year()).map_err(|_| ZoneProblem::OutOfRange)?;
    let month = i8::try_from(date.month()).map_err(|_| ZoneProblem::OutOfRange)?;
    let day = i8::try_from(date.day()).map_err(|_| ZoneProblem::OutOfRange)?;
    let part = |v: u8| i8::try_from(v).map_err(|_| ZoneProblem::OutOfRange);
    Civil::new(
        year,
        month,
        day,
        part(local.hour())?,
        part(local.minute())?,
        part(local.second())?,
        0,
    )
    .map_err(|_| ZoneProblem::OutOfRange)
}

fn local_of(civil: Civil) -> Result<LocalDateTime, ZoneProblem> {
    let text = format!(
        "{:04}-{:02}-{:02}",
        civil.year(),
        civil.month(),
        civil.day()
    );
    let date = Date::parse(&text).map_err(|_| ZoneProblem::OutOfRange)?;
    let part = |v: i8| u8::try_from(v).map_err(|_| ZoneProblem::OutOfRange);
    LocalDateTime::new(
        date,
        part(civil.hour())?,
        part(civil.minute())?,
        part(civil.second())?,
    )
    .map_err(|_| ZoneProblem::OutOfRange)
}
