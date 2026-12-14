//! `MediaTypeName`: a media type in the form of RFC 6838, the value of the basic type `mediaType`.
//!
//! Pattern: Value object, Adapter (`BasicValue`) – the crate `mediatype` reads the syntax; this type only adds the two
//! rules of the basic type: no parameters, and one canonical text (lower case). Whether a module can SHOW the type
//! (`application/x-evil`) is not decided here: the syntax is the contract, the module refuses what it cannot show.

use mediatype::{MediaTypeBuf, ReadParams};

use crate::types_capnp::BasicType;
use crate::{BasicValue, TypeProblem};

/// A media type `type/subtype` or `type/subtype+suffix`, canonical lower case, no parameters.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MediaTypeName(String);

impl MediaTypeName {
    /// The type as text, e.g. `text/markdown`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl BasicValue for MediaTypeName {
    const KIND: BasicType = BasicType::MediaType;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let parsed: MediaTypeBuf = t.parse().map_err(|_| TypeProblem::BadMediaType)?;
        if parsed.params().next().is_some() {
            return Err(TypeProblem::BadMediaType);
        }
        Ok(Self(parsed.to_string().to_ascii_lowercase()))
    }

    fn canonical(&self) -> String {
        self.0.clone()
    }
}
