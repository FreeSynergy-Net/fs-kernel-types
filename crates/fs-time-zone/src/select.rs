//! Choosing the tz database in use: the newest of system and bundled.
//!
//! Pattern: Factory - builds the `ZoneSource` strategy: the system copy when it exists and its version is not older
//! than the bundled one (ties go to the system), otherwise the bundled copy. On wasm that is always the bundled one.

use crate::{BundledTzdb, SystemTzdb, ZoneSource};

/// The source to use: system when at least as new as the bundled copy, else bundled.
#[must_use]
pub fn preferred() -> Box<dyn ZoneSource> {
    let bundled = BundledTzdb::new();
    match SystemTzdb::detect() {
        Ok(system) if system.version() >= bundled.version() => Box::new(system),
        _ => Box::new(bundled),
    }
}
