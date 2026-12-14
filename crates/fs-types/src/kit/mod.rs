//! `kit`: reusable groups of fields (person reference, wall-clock time, measure) described once (ADR 0098).
//!
//! Pattern: Value Object – a kit is a `const` description (fields, basic type, required, standard); every kit is its own
//! object, a new kit is a new `const`, and the existing code stays unchanged. No trait: kits differ in data, not in
//! behaviour. Left open on purpose: when sub-table kits (address) come, the storage form differs and a `KitForm`
//! strategy is added then (see the cut `SCHNITT-t1c-kit-t2`).
//!
//! This file only names the parts: the types are in `model.rs`, the three kits in `catalog.rs`, the description in
//! `describe.rs`.

mod catalog;
mod creative_work;
mod describe;
mod document;
mod model;

pub use catalog::{ALL, MEASURE, OBJECT, OBJECT_STANDARD, PERSON_REF, WALL_TIME, WALL_TIME_KINDS};
pub use creative_work::{CREATIVE_WORK, CREATIVE_WORK_STANDARD};
pub use document::{DOCUMENT, DOCUMENT_DEFAULT_MEDIA_TYPE, DOCUMENT_STANDARD, PAGE_STANDARD};
pub use model::{Kit, KitField};
#[cfg(feature = "conformance")]
pub mod cost_kind;
#[cfg(feature = "conformance")]
pub mod currency;
#[cfg(feature = "conformance")]
pub mod inheritance;
#[cfg(feature = "conformance")]
mod inheritance_creative_work;
#[cfg(feature = "conformance")]
mod inheritance_narrowing;
#[cfg(feature = "conformance")]
mod inheritance_object;
#[cfg(feature = "conformance")]
pub mod quantity;
#[cfg(feature = "conformance")]
pub mod variants;
