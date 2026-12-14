//! [`Model`]: the 3D value, a reference to a glTF 2.0 model.
//!
//! Pattern: Value Object – a reference to a glTF 2.0 model (AS2-style like [`Image`](crate::Image)). The media type is
//! the glTF registration of IANA (`model/gltf-binary`, `model/gltf+json`), fixed by the standard, so it is allowed in
//! code; the bytes live in ONE media object, never here.

use crate::{BasicValue, MediaTypeName, Reference, TypeProblem};

/// The two media types IANA registers for glTF 2.0.
const GLTF_TYPES: [&str; 2] = ["model/gltf-binary", "model/gltf+json"];

/// Pattern: Value Object – a glTF 2.0 model: where it is and which of the two glTF types it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Model {
    uri: Reference,
    media_type: MediaTypeName,
}

impl Model {
    /// A model at `uri` of this media type.
    ///
    /// # Errors
    /// [`TypeProblem::BadMediaType`]: it is neither `model/gltf-binary` nor `model/gltf+json`.
    pub fn new(uri: Reference, media_type: MediaTypeName) -> Result<Self, TypeProblem> {
        if GLTF_TYPES.contains(&media_type.as_str()) {
            Ok(Self { uri, media_type })
        } else {
            Err(TypeProblem::BadMediaType)
        }
    }

    /// Where the model is.
    #[must_use]
    pub fn uri(&self) -> &Reference {
        &self.uri
    }

    /// Its glTF media type.
    #[must_use]
    pub fn media_type(&self) -> &MediaTypeName {
        &self.media_type
    }

    /// The media type as the outer edge writes it (`model/gltf-binary`), for a caller that only holds the text.
    ///
    /// # Errors
    /// The problem of the media type, or [`TypeProblem::BadMediaType`] for a type that is not glTF.
    pub fn parse(uri: Reference, media_type: &str) -> Result<Self, TypeProblem> {
        Self::new(uri, MediaTypeName::parse(media_type)?)
    }
}
