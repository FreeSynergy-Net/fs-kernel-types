//! The tz database of the operating system.
//!
//! Pattern: Strategy (concrete kind `system`) - follows the OS's tz updates; only usable when its version can be
//! read. On wasm (target family) there is no such database: the type exists, `detect` answers `NotOnThisPlatform`,
//! and no file system call is compiled.

use crate::ZoneProblem;

/// A system zoneinfo directory with a known version.
pub struct SystemTzdb {
    #[cfg(not(target_family = "wasm"))]
    inner: native::Inner,
    #[cfg(target_family = "wasm")]
    inner: std::convert::Infallible,
}

impl SystemTzdb {
    /// The system database of this platform (`$TZDIR`, then the usual directories).
    ///
    /// # Errors
    /// `NotOnThisPlatform` on wasm; `NoDatabase` when no directory has a readable version.
    pub fn detect() -> Result<Self, ZoneProblem> {
        #[cfg(not(target_family = "wasm"))]
        {
            native::detect().map(|inner| Self { inner })
        }
        #[cfg(target_family = "wasm")]
        {
            Err(ZoneProblem::NotOnThisPlatform)
        }
    }

    /// A given zoneinfo directory.
    ///
    /// # Errors
    /// `NoDatabase` when it has no readable database or version.
    #[cfg(not(target_family = "wasm"))]
    pub fn from_dir(dir: &std::path::Path) -> Result<Self, ZoneProblem> {
        native::Inner::from_dir(dir).map(|inner| Self { inner })
    }
}

#[cfg(not(target_family = "wasm"))]
mod native {
    use std::path::{Path, PathBuf};

    use fs_kernel_types::TimeZoneName;
    use jiff::tz::{TimeZone, TimeZoneDatabase};

    use crate::bundled::names_of;
    use crate::source::{SourceKind, TzVersion, ZoneSource};
    use crate::{SystemTzdb, ZoneProblem};

    /// Directories searched after `$TZDIR` (the places an OS keeps its zoneinfo).
    const DIRS: [&str; 4] = [
        "/usr/share/zoneinfo",
        "/usr/lib/zoneinfo",
        "/usr/share/lib/zoneinfo",
        "/etc/zoneinfo",
    ];

    pub(super) struct Inner {
        db: TimeZoneDatabase,
        version: TzVersion,
    }

    impl Inner {
        pub(super) fn from_dir(dir: &Path) -> Result<Self, ZoneProblem> {
            let version = dir_version(dir).ok_or(ZoneProblem::NoDatabase)?;
            let db = TimeZoneDatabase::from_dir(dir).map_err(|_| ZoneProblem::NoDatabase)?;
            Ok(Self { db, version })
        }
    }

    pub(super) fn detect() -> Result<Inner, ZoneProblem> {
        let mut dirs: Vec<PathBuf> = std::env::var_os("TZDIR")
            .map(PathBuf::from)
            .into_iter()
            .collect();
        dirs.extend(DIRS.map(PathBuf::from));
        dirs.iter()
            .filter(|d| d.is_dir())
            .find_map(|d| Inner::from_dir(d).ok())
            .ok_or(ZoneProblem::NoDatabase)
    }

    /// `# version 2026e` (first line of `tzdata.zi`) or the content of a `+VERSION` file.
    fn dir_version(dir: &Path) -> Option<TzVersion> {
        if let Ok(zi) = std::fs::read_to_string(dir.join("tzdata.zi"))
            && let Some(v) = zi.lines().next().and_then(|l| l.strip_prefix("# version "))
            && let Some(v) = TzVersion::new(v)
        {
            return Some(v);
        }
        std::fs::read_to_string(dir.join("+VERSION"))
            .ok()
            .and_then(|s| TzVersion::new(&s))
    }

    impl ZoneSource for SystemTzdb {
        fn kind(&self) -> SourceKind {
            SourceKind::System
        }

        fn version(&self) -> Option<TzVersion> {
            Some(self.inner.version.clone())
        }

        fn lookup(&self, name: &TimeZoneName) -> Option<TimeZone> {
            self.inner.db.get(name.name()).ok()
        }

        fn names(&self) -> Vec<TimeZoneName> {
            names_of(&self.inner.db)
        }
    }
}

#[cfg(target_family = "wasm")]
impl crate::ZoneSource for SystemTzdb {
    fn kind(&self) -> crate::SourceKind {
        match self.inner {}
    }

    fn version(&self) -> Option<crate::TzVersion> {
        match self.inner {}
    }

    fn lookup(&self, _name: &fs_kernel_types::TimeZoneName) -> Option<jiff::tz::TimeZone> {
        match self.inner {}
    }

    fn names(&self) -> Vec<fs_kernel_types::TimeZoneName> {
        match self.inner {}
    }
}
