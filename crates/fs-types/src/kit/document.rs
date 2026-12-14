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

/// The media type `content` has when nobody says otherwise: `CommonMark`. ONE constant, data for a frontend or module
/// that offers a default; there is no list of allowed types (the field accepts any syntactically valid media type).
pub const DOCUMENT_DEFAULT_MEDIA_TYPE: &str = "text/markdown";

/// The OWN fields of `Document` (the fields of `CreativeWork` come first when it is resolved). Not a storage group, so
/// not in `kit::ALL`. Only ever appended.
///
/// - `content`: the text itself, in the form `media_type` names; optional (an empty document is a document).
/// - `media_type`: required; a media type of RFC 6838 (basic type `mediaType`, e.g. [`DOCUMENT_DEFAULT_MEDIA_TYPE`] or
///   `text/x-rust`). A word that is no media type (`markdown`) is refused; `application/x-evil` passes the field check:
///   the module refuses what it cannot show.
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
            B::MediaType,
            "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-mediatype",
        )
        .required()
        .label("document.media-type"),
    ],
);
