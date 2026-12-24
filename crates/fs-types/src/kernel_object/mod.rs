//! The root mechanism of the sealed class `kernel-object`: the pure values only.
//!
//! Pattern: Value Object - plain values the kernel above this crate builds on. Nothing here signs, verifies, stores or
//! admits: the sealed value and its one admit door live in a kernel crate above types and signing (cut A1, 24.12.2026).
//!
//! * [`KernelName`]: the reserved namespace word `kernel.<name>`; [`reserves`] and [`same_name_folded`] are the two
//!   comparisons of the reuse and prefix checks.
//! * [`Fingerprint`] and [`Anchor`]: the trust anchor as opaque bytes. There is no function that rotates it. The sealed crate's `admit` must use the COMPILED anchor const, never an `Anchor` argument.
//! * [`ContentDigest`]: the digest of content, a type of its own (never a `Fingerprint`).
//! * [`FloorFact`], [`FloorList`], [`floor_encoding`] and the macro `floor_facts!` (at the crate root): the floor facts,
//!   each written once.
//! * [`HighWater`] and [`Rollback`]: the rollback mark as a value; keeping it outside the store is the host's job.
//!
//! This is the root of the closed set of kernel objects, not a value type for programs.

mod content_digest;
mod fingerprint;
mod floor;
mod floor_macro;
mod high_water;
mod name;

pub use content_digest::{CONTENT_DIGEST_LEN, ContentDigest};
pub use fingerprint::{Anchor, FINGERPRINT_LEN, Fingerprint};
pub use floor::{FloorEncoding, FloorFact, FloorList, floor_encoding};
pub use high_water::{HighEntry, HighWater, Rollback};
pub use name::{KERNEL_NAME_MAX, KERNEL_NAMESPACE, KernelName, reserves, same_name_folded};
