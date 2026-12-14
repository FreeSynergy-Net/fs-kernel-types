//! The kit of the base kind `Document`: what a written document has beyond a creative work.
//!
//! Pattern: Value Object (compile-time Builder) – `kit::DOCUMENT` is const data, the one source of the own fields of the
//! base kind `Document` (AS2 `Document`), which extends `CreativeWork`. `Page` (AS2 `Page`) adds no field.

use super::{Kit, KitField};
use crate::types_capnp::BasicType as B;

/// The standard of the base kind `Document`.
pub const DOCUMENT_STANDARD: &str =
    "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-document";

/// The standard of the base kind `Page`.
pub const PAGE_STANDARD: &str = "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-page";

/// The words of the `media_type` field of [`DOCUMENT`]: how `content` is written. A choice word is a label key (no
/// slash), so `markdown` stands for the media type `text/markdown` (`CommonMark`) and `plain` for `text/plain`. `CommonMark`
/// is first, so it is the default a frontend offers. The list grows by appending (data, no format registry here).
pub const DOCUMENT_MEDIA_TYPES: &[&str] = &["markdown", "plain"];

/// The OWN fields of `Document` (the fields of `CreativeWork` come first when it is resolved). Not a storage group, so
/// not in `kit::ALL`. Only ever appended.
///
/// - `content`: the text itself, in the form `media_type` names; optional (an empty document is a document).
/// - `media_type`: required; one of [`DOCUMENT_MEDIA_TYPES`]. Another word is refused by the field check.
pub const DOCUMENT: Kit = Kit::new(
    "document",
    DOCUMENT_STANDARD,
    "application/activity+json",
    &[
        KitField::new(
            "content",
            B::MultilineText,
            "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-content",
        )
        .label("document.content"),
        KitField::new(
            "media_type",
            B::Choice,
            "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-mediatype",
        )
        .required()
        .choices(DOCUMENT_MEDIA_TYPES)
        .label("document.media-type"),
    ],
);
