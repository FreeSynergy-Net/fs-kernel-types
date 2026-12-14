//! The kit of the base kind `ResourceSpecification`: what kind of thing a resource, an intent or a recipe line names.
//!
//! Pattern: Value Object (compile-time Builder) - `kit::RESOURCE_SPECIFICATION` is const data, the one source of the own
//! fields of the base kind `ResourceSpecification`, which extends `Object` (trait review of TP-1, T2). `Product` and
//! `ProductGroup` are kinds of it, declared on the sheet of the resource module; this crate holds only the base. The words
//! follow schema.org where it has them (`Thing`: name, description); the `ValueFlows` words are added when its text is read (card G-VF).

use super::{Kit, KitField};
use crate::types_capnp::BasicType as B;

/// The standard of the base kind `ResourceSpecification` (schema.org `Thing`, the nearest word; the `ValueFlows` IRI follows with card G-VF).
pub const RESOURCE_SPECIFICATION_STANDARD: &str = "https://schema.org/Thing";

/// The standard named by the fields that have no schema.org word.
const OWN_FIELD_STANDARD: &str =
    "TP-1 review T2: own field of the specification (ValueFlows word: card G-VF)";

/// The OWN fields of `ResourceSpecification` (those of `Object` come first when it is resolved). Not a storage group, so not
/// in `kit::ALL`. Only ever appended.
///
/// - `name`: one line, required.
/// - `description`: optional.
/// - `default_unit`: the unit an amount of this thing is counted in, written as a unit text (`ucum:kg`, `ucum:{piece}`);
///   read as a `UnitRef` at the edge of the module, optional.
/// - `dimension`: the NAME of the dimension that unit belongs to (`mass`), an entry of the dimension registry (data); optional.
///
/// Not here, on purpose: what a seller has. Price, stock, condition and place live in the seller's resource and intent, never
/// in the specification (review T4).
pub const RESOURCE_SPECIFICATION: Kit = Kit::new(
    "resource_specification",
    RESOURCE_SPECIFICATION_STANDARD,
    "application/activity+json",
    &[
        KitField::new("name", B::Text, "https://schema.org/name")
            .required()
            .label("resource-specification.name"),
        KitField::new(
            "description",
            B::MultilineText,
            "https://schema.org/description",
        )
        .label("resource-specification.description"),
        KitField::new("default_unit", B::Text, OWN_FIELD_STANDARD)
            .label("resource-specification.default-unit"),
        KitField::new("dimension", B::Text, OWN_FIELD_STANDARD)
            .label("resource-specification.dimension"),
    ],
);
