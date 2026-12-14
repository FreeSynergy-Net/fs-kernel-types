//! The kit of the base kind `CreativeWork`: the fields every creative work has.
//!
//! Pattern: Value Object (compile-time Builder) – `kit::CREATIVE_WORK` is const data, the one source of the fields of
//! the base kind `CreativeWork` (schema.org), which extends `Object`.

use super::{Kit, KitField};
use crate::types_capnp::BasicType as B;

/// The standard of the base kind `CreativeWork`.
pub const CREATIVE_WORK_STANDARD: &str = "https://schema.org/CreativeWork";

/// The OWN fields of `CreativeWork` (the fields of `Object` come first when it is resolved). All are editable and
/// optional, so a kind with a second parent that also has `name` or `description` can agree with them (diamond rule).
/// Not a storage group, so not in `kit::ALL`. Only ever appended.
///
/// - `name`: one line; a text object (all languages in one object) arrives with the text-object basic type.
/// - `licence`: a REFERENCE BY NAME, an SPDX-like expression as plain text; the value objects live in the crate
///   `fs-kernel-license`, which parses and checks it at the edge of the module (this crate does not depend on it).
/// - Not here, on purpose: `look` (poster, trailer). A work's media are `Depiction` variants (`variants::Depiction`):
///   one media object per medium, named by `MediaRef`; a work never holds bytes or a path, and no field repeats them.
pub const CREATIVE_WORK: Kit = Kit::new(
    "creative_work",
    CREATIVE_WORK_STANDARD,
    "application/activity+json",
    &[
        KitField::new("name", B::Text, "https://schema.org/name").label("creative-work.name"),
        KitField::new(
            "description",
            B::MultilineText,
            "https://schema.org/description",
        )
        .label("creative-work.description"),
        KitField::new(
            "date_published",
            B::Date,
            "https://schema.org/datePublished",
        )
        .label("creative-work.date-published"),
        KitField::new("in_language", B::Language, "https://schema.org/inLanguage")
            .label("creative-work.in-language"),
        KitField::new("licence", B::Text, "https://schema.org/license")
            .label("creative-work.licence"),
    ],
);
