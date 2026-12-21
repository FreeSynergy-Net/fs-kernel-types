//! The tz database compiled into the binary.
//!
//! Pattern: Strategy (concrete kind `bundled`) - always available, also on wasm; the version is fixed at build time.

use fs_kernel_types::{BasicValue, TimeZoneName};
use jiff::tz::{TimeZone, TimeZoneDatabase};

use crate::source::{SourceKind, TzVersion, ZoneSource};

/// The copy bundled in `jiff-tzdb`.
pub struct BundledTzdb {
    db: TimeZoneDatabase,
}

impl BundledTzdb {
    /// The bundled database.
    #[must_use]
    pub fn new() -> Self {
        Self {
            db: TimeZoneDatabase::bundled(),
        }
    }
}

impl Default for BundledTzdb {
    fn default() -> Self {
        Self::new()
    }
}

impl ZoneSource for BundledTzdb {
    fn kind(&self) -> SourceKind {
        SourceKind::Bundled
    }

    fn version(&self) -> Option<TzVersion> {
        jiff_tzdb::VERSION.and_then(TzVersion::new)
    }

    fn lookup(&self, name: &TimeZoneName) -> Option<TimeZone> {
        self.db.get(name.name()).ok()
    }

    fn names(&self) -> Vec<TimeZoneName> {
        names_of(&self.db)
    }
}

/// Every name of a jiff database that is a valid `TimeZoneName` (shared with the system source).
pub(crate) fn names_of(db: &TimeZoneDatabase) -> Vec<TimeZoneName> {
    db.available()
        .filter_map(|n| TimeZoneName::parse(n.as_str()).ok())
        .collect()
}
