//! Time zones: the one `Zone` (UTC or IANA) that turns a wall-clock time into UTC and back, and the trait `ZoneSource`
//! that says where the zone rules come from.
//!
//! * [`Zone`] (Pattern: Value Object) holds an [`IanaZone`], which holds a [`fs_kernel_types::TimeZoneName`] (the one
//!   name type; there is no second one) and the rules; the conversion logic lives in the object.
//! * [`ZoneSource`] (Pattern: Strategy) has two kinds: [`SystemTzdb`] (preferred: the tz database of the operating
//!   system) and [`BundledTzdb`] (fallback: the copy inside `jiff-tzdb`). [`preferred`] picks the newest.
//! * [`kit::zone_source::run`] is the conformance kit every source runs.
//!
//! On wasm there is no system tz database: [`SystemTzdb::detect`] answers [`ZoneProblem::NotOnThisPlatform`] and
//! the crate still compiles (the cfg is by target family).

#![forbid(unsafe_code)]

mod bundled;
pub mod kit;
mod offset;
mod problem;
mod select;
mod source;
mod system;
mod zone;

pub use bundled::BundledTzdb;
pub use offset::UtcOffset;
pub use problem::ZoneProblem;
pub use select::preferred;
pub use source::{SourceKind, TzVersion, ZoneSource};
pub use system::SystemTzdb;
pub use zone::{IanaZone, Zone};
