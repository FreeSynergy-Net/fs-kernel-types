//! The kits of the media kinds: `MediaObject` and the three kinds that extend it.
//!
//! Pattern: Value Object (compile-time Builder) – `kit::MEDIA_OBJECT`, `IMAGE_OBJECT`, `AUDIO_OBJECT`, `VIDEO_OBJECT` are
//! const data, the one source of the own fields of the media kinds (schema.org `MediaObject` and its three kinds).
//! `MediaObject` extends `CreativeWork` the way `Document` does; each of the other three extends `MediaObject`. A
//! media object holds the ONE reference to its stored bytes (R2): a work never holds bytes or a path, it holds the
//! NAME of the media object ([`MediaRef`](crate::MediaRef)).

use super::{Kit, KitField};
use crate::types_capnp::BasicType as B;

/// The standard of the base kind `MediaObject`.
pub const MEDIA_OBJECT_STANDARD: &str = "https://schema.org/MediaObject";
/// The standard of the kind `ImageObject`.
pub const IMAGE_OBJECT_STANDARD: &str = "https://schema.org/ImageObject";
/// The standard of the kind `AudioObject`.
pub const AUDIO_OBJECT_STANDARD: &str = "https://schema.org/AudioObject";
/// The standard of the kind `VideoObject`.
pub const VIDEO_OBJECT_STANDARD: &str = "https://schema.org/VideoObject";

/// The dimension a size in bytes belongs to (the UCUM property of `By`, `amount-of-information`); the entry is DATA, see `media_dimensions`.
pub const SIZE_DIMENSION: &str = "amount-of-information";
/// The dimension a width or height in pixels belongs to; the entry is DATA, see `media_dimensions`.
pub const PIXEL_DIMENSION: &str = "pixel-count";

/// The OWN fields of `MediaObject` (those of `CreativeWork` come first when it is resolved). Not a storage group, so
/// not in `kit::ALL`. Only ever appended.
///
/// - `content`: the ONE reference to the stored bytes; its checksum is the identity per OWNER (two owners holding the
///   same bytes hold two media objects). Required.
/// - `encoding_format`: the media type of the bytes (RFC 6838); required. Which family fits a kind is
///   [`MediaKit::admits`](super::MediaKit::admits).
/// - `content_size`: a measure in bytes (dimension [`SIZE_DIMENSION`], unit `ucum:By`), optional.
/// - `upload_date`: when it was stored, optional.
pub const MEDIA_OBJECT: Kit = Kit::new(
    "media_object",
    MEDIA_OBJECT_STANDARD,
    "application/activity+json",
    &[
        KitField::new("content", B::Reference, "https://schema.org/contentUrl")
            .required()
            .label("media-object.content"),
        KitField::new(
            "encoding_format",
            B::MediaType,
            "https://schema.org/encodingFormat",
        )
        .required()
        .label("media-object.encoding-format"),
        KitField::new("content_size", B::Measure, "https://schema.org/contentSize")
            .dimension(SIZE_DIMENSION)
            .label("media-object.content-size"),
        KitField::new("upload_date", B::Date, "https://schema.org/uploadDate")
            .label("media-object.upload-date"),
    ],
);

/// The OWN fields of `ImageObject` (those of `MediaObject` first): `width` and `height` in pixels, optional (a vector
/// image may have none). Only ever appended.
pub const IMAGE_OBJECT: Kit = Kit::new(
    "image_object",
    IMAGE_OBJECT_STANDARD,
    "application/activity+json",
    &[
        KitField::new("width", B::Measure, "https://schema.org/width")
            .dimension(PIXEL_DIMENSION)
            .label("image-object.width"),
        KitField::new("height", B::Measure, "https://schema.org/height")
            .dimension(PIXEL_DIMENSION)
            .label("image-object.height"),
    ],
);

/// The OWN fields of `AudioObject` (those of `MediaObject` first): `duration`, optional. Only ever appended.
pub const AUDIO_OBJECT: Kit = Kit::new(
    "audio_object",
    AUDIO_OBJECT_STANDARD,
    "application/activity+json",
    &[
        KitField::new("duration", B::Duration, "https://schema.org/duration")
            .label("audio-object.duration"),
    ],
);

/// The OWN fields of `VideoObject` (those of `MediaObject` first): `duration`, `width`, `height`, all optional. Only
/// ever appended.
pub const VIDEO_OBJECT: Kit = Kit::new(
    "video_object",
    VIDEO_OBJECT_STANDARD,
    "application/activity+json",
    &[
        KitField::new("duration", B::Duration, "https://schema.org/duration")
            .label("video-object.duration"),
        KitField::new("width", B::Measure, "https://schema.org/width")
            .dimension(PIXEL_DIMENSION)
            .label("video-object.width"),
        KitField::new("height", B::Measure, "https://schema.org/height")
            .dimension(PIXEL_DIMENSION)
            .label("video-object.height"),
    ],
);
