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
mod collection;
mod creative_work;
mod describe;
mod document;
mod media_kit;
mod media_object;
mod media_units;
mod model;
mod resource_specification;

pub use catalog::{ALL, MEASURE, OBJECT, OBJECT_STANDARD, PERSON_REF, WALL_TIME, WALL_TIME_KINDS};
pub use collection::{COLLECTION, COLLECTION_STANDARD, LIST_STANDARD, ORDERED_COLLECTION_STANDARD};
pub use creative_work::{CREATIVE_WORK, CREATIVE_WORK_STANDARD};
pub use document::{DOCUMENT, DOCUMENT_DEFAULT_MEDIA_TYPE, DOCUMENT_STANDARD, PAGE_STANDARD};
pub use media_kit::{MEDIA_KITS, MediaKit};
pub use media_object::{
    AUDIO_OBJECT, AUDIO_OBJECT_STANDARD, IMAGE_OBJECT, IMAGE_OBJECT_STANDARD, MEDIA_OBJECT,
    MEDIA_OBJECT_STANDARD, PIXEL_DIMENSION, SIZE_DIMENSION, VIDEO_OBJECT, VIDEO_OBJECT_STANDARD,
};
pub use media_units::media_dimensions;
pub use model::{Kit, KitField};
pub use resource_specification::{RESOURCE_SPECIFICATION, RESOURCE_SPECIFICATION_STANDARD};
#[cfg(feature = "conformance")]
pub mod cost_kind;
#[cfg(feature = "conformance")]
pub mod currency;
#[cfg(feature = "conformance")]
pub mod field_states;
#[cfg(feature = "conformance")]
pub mod inheritance;
#[cfg(feature = "conformance")]
mod inheritance_creative_work;
#[cfg(feature = "conformance")]
mod inheritance_lineage;
#[cfg(feature = "conformance")]
mod inheritance_narrowing;
#[cfg(feature = "conformance")]
mod inheritance_object;
#[cfg(feature = "conformance")]
pub mod quantity;
#[cfg(feature = "conformance")]
pub mod rank_scheme;
#[cfg(all(test, feature = "conformance"))]
mod rank_scheme_tests;
#[cfg(feature = "conformance")]
pub mod shows;
#[cfg(feature = "conformance")]
pub mod synonyms;
#[cfg(feature = "conformance")]
pub mod variants;
