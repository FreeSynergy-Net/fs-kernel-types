//! [`MediaKit`]: a media kit with the family of media types its bytes may have.
//!
//! Pattern: Specification – one object per media kind; told a media type, it says yes or no. The four objects are data
//! (`MEDIA_KITS`); a new media kind is a new entry, and the decision lives in the object, not in a `match` outside.

use super::{AUDIO_OBJECT, IMAGE_OBJECT, Kit, MEDIA_OBJECT, VIDEO_OBJECT};
use crate::{MediaTypeName, TypeProblem};

/// Pattern: Specification – a media kit, the kit it extends and the top-level media type its `encoding_format` must
/// have (`image`, `audio`, `video`; empty = any).
#[derive(Clone, Copy, Debug)]
pub struct MediaKit {
    kit: &'static Kit,
    parent: Option<&'static Kit>,
    top_level: &'static str,
}

impl MediaKit {
    /// The kit with its own fields.
    #[must_use]
    pub fn kit(&self) -> &'static Kit {
        self.kit
    }

    /// The media kit it extends; `None` for `MediaObject`, which extends `CreativeWork`.
    #[must_use]
    pub fn parent(&self) -> Option<&'static Kit> {
        self.parent
    }

    /// Does this media type fit the kit? `image/*` (including `image/svg+xml`) for `ImageObject`, `audio/*` for
    /// `AudioObject`, `video/*` for `VideoObject`, anything for `MediaObject`.
    ///
    /// # Errors
    /// [`TypeProblem::BadMediaType`]: the type belongs to another family.
    pub fn admits(&self, media_type: &MediaTypeName) -> Result<(), TypeProblem> {
        let family = media_type.as_str().split_once('/').map(|(top, _)| top);
        if self.top_level.is_empty() || family == Some(self.top_level) {
            Ok(())
        } else {
            Err(TypeProblem::BadMediaType)
        }
    }
}

/// The four media kits, parents first: `MediaObject`, `ImageObject`, `AudioObject`, `VideoObject`.
pub const MEDIA_KITS: [MediaKit; 4] = [
    MediaKit {
        kit: &MEDIA_OBJECT,
        parent: None,
        top_level: "",
    },
    MediaKit {
        kit: &IMAGE_OBJECT,
        parent: Some(&MEDIA_OBJECT),
        top_level: "image",
    },
    MediaKit {
        kit: &AUDIO_OBJECT,
        parent: Some(&MEDIA_OBJECT),
        top_level: "audio",
    },
    MediaKit {
        kit: &VIDEO_OBJECT,
        parent: Some(&MEDIA_OBJECT),
        top_level: "video",
    },
];
