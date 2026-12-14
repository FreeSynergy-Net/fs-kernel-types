//! `Model`: a 3D model reachable by a link, glTF 2.0.
//!
//! Pattern: Value Object – a reference to a glTF 2.0 model (AS2-style like [`Image`](crate::Image)); the media type is
//! one of the two IANA glTF types, fixed by the standard. Reading the model is not the job of a basic type.

use crate::{MediaType, Reference, TypeProblem};

/// IANA media types of glTF 2.0 (binary `.glb`, JSON `.gltf`): facts of the standard.
const GLTF_TYPES: [&str; 2] = ["model/gltf-binary", "model/gltf+json"];

/// Pattern: Value Object – a glTF 2.0 model: where it is and which of the two glTF media types it has.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Model {
    uri: Reference,
    media_type: MediaType,
}

impl Model {
    /// Make a model. The media type is compared without regard to case and kept in lower case.
    ///
    /// # Errors
    /// [`TypeProblem::NotModel`] for a media type that is not `model/gltf-binary` or `model/gltf+json`.
    pub fn new(uri: Reference, mut media_type: MediaType) -> Result<Self, TypeProblem> {
        media_type.0 = media_type.0.trim().to_ascii_lowercase();
        if !GLTF_TYPES.contains(&media_type.0.as_str()) {
            return Err(TypeProblem::NotModel);
        }
        Ok(Self { uri, media_type })
    }

    /// The link.
    #[must_use]
    pub fn uri(&self) -> &Reference {
        &self.uri
    }

    /// The media type, lower case.
    #[must_use]
    pub fn media_type(&self) -> &MediaType {
        &self.media_type
    }
}
