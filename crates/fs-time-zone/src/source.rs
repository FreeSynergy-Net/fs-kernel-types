//! The `ZoneSource` contract: where time zone rules come from.
//!
//! Pattern: Strategy + Template method - an implementor says how to look a zone up (`lookup`), which names it knows
//! (`names`) and which database version it is; making a [`Zone`] and listing names for a picker are provided methods,
//! so every source behaves the same.

use fs_kernel_types::{Page, TimeZoneName};
use jiff::tz::TimeZone;

use crate::{IanaZone, Zone, ZoneProblem};

/// Which kind of source this is (a closed pair; read in one place, the kit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceKind {
    /// The tz database of the operating system (preferred).
    System,
    /// The copy compiled into the binary (fallback).
    Bundled,
}

/// The version of a tz database, e.g. `2026e` (`<year><letter>`: text order is time order).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TzVersion(String);

impl TzVersion {
    /// A version as the database writes it; none for an empty text.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let t = text.trim();
        (!t.is_empty()).then(|| Self(t.to_owned()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A tz database with a version.
pub trait ZoneSource: Send + Sync {
    /// Which kind of source this is.
    fn kind(&self) -> SourceKind;

    /// Version of the database, when it is known.
    fn version(&self) -> Option<TzVersion>;

    /// The raw rules of a zone, if the database knows it.
    fn lookup(&self, name: &TimeZoneName) -> Option<TimeZone>;

    /// All zone names of this database that are valid [`TimeZoneName`]s.
    fn names(&self) -> Vec<TimeZoneName>;

    /// The zone of a name.
    ///
    /// # Errors
    /// `UnknownZone` when this database does not have it.
    fn zone(&self, name: &TimeZoneName) -> Result<Zone, ZoneProblem> {
        let tz = self
            .lookup(name)
            .ok_or_else(|| ZoneProblem::UnknownZone(name.clone()))?;
        Ok(Zone::Iana(IanaZone::new(name.clone(), tz)))
    }

    /// The zone names of this source, sorted, for a picker (one page: a zone list is short).
    fn zone_names(&self) -> Page<TimeZoneName> {
        let mut items = self.names();
        items.sort();
        items.dedup();
        Page { items, next: None }
    }
}
