//! The name of a shared object.
//!
//! Pattern: Value Object under the Layer Supertype [`CheckedName`] – parsed once at the edge, one spelling only.

use crate::{CheckedName, TypeProblem};

/// The longest name, in bytes.
pub const OBJECT_NAME_MAX: usize = 96;
/// The most segments a name has.
pub const OBJECT_NAME_SEGMENTS_MAX: usize = 8;

/// Pattern: Value Object – which rule of a name is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NameProblem {
    /// Nothing written.
    Empty,
    /// More than [`OBJECT_NAME_MAX`] bytes.
    TooLong,
    /// Only one segment: a name is `namespace.path`.
    NoNamespace,
    /// More than [`OBJECT_NAME_SEGMENTS_MAX`] segments.
    TooManySegments,
    /// Two dots in a row, or a dot at an end.
    EmptySegment,
    /// Something other than a lower-case ASCII letter, a digit, `-` or `.`.
    Character,
    /// A `-` at an end of a segment, or two in a row.
    Hyphen,
}

impl From<NameProblem> for TypeProblem {
    fn from(problem: NameProblem) -> Self {
        match problem {
            NameProblem::Empty => Self::Empty,
            NameProblem::TooLong => Self::TooLong,
            _ => Self::Character,
        }
    }
}

impl std::fmt::Display for NameProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = match self {
            Self::Empty => "empty",
            Self::TooLong => "too-long",
            Self::NoNamespace => "no-namespace",
            Self::TooManySegments => "too-many-segments",
            Self::EmptySegment => "empty-segment",
            Self::Character => "character",
            Self::Hyphen => "hyphen",
        };
        write!(f, "name.{code}")
    }
}

impl std::error::Error for NameProblem {}

/// Pattern: Value Object – the short, stable, readable name of a shared object (`common.cancel`,
/// `icon.document-save`): 2 to 8 dot-separated segments, each `[a-z0-9]+(-[a-z0-9]+)*`, at most 96 bytes. The first
/// segment is the namespace.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectName(String);

/// Pattern: Value Object – the first segment of an [`ObjectName`]: who owns the name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Namespace(String);

impl ObjectName {
    /// The name `written`, kept exactly as written.
    ///
    /// # Errors
    /// The broken rule.
    pub fn parse(written: &str) -> Result<Self, NameProblem> {
        if written.is_empty() {
            return Err(NameProblem::Empty);
        }
        if written.len() > OBJECT_NAME_MAX {
            return Err(NameProblem::TooLong);
        }
        let inside = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.');
        if !written.bytes().all(inside) {
            return Err(NameProblem::Character);
        }
        let mut segments = 0;
        for segment in written.split('.') {
            if segment.is_empty() {
                return Err(NameProblem::EmptySegment);
            }
            if segment.split('-').any(str::is_empty) {
                return Err(NameProblem::Hyphen);
            }
            segments += 1;
        }
        if segments < 2 {
            return Err(NameProblem::NoNamespace);
        }
        if segments > OBJECT_NAME_SEGMENTS_MAX {
            return Err(NameProblem::TooManySegments);
        }
        Ok(Self(written.to_owned()))
    }

    /// The name as text, for the outer edge only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The owner of the name: its first segment.
    #[must_use]
    pub fn namespace(&self) -> Namespace {
        let head = self.0.split_once('.').map_or(&*self.0, |(head, _)| head);
        Namespace(head.to_owned())
    }
}

impl CheckedName for ObjectName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        Self::parse(text).map_err(TypeProblem::from)
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl Namespace {
    /// The namespace as text, for the outer edge only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ObjectName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::fmt::Display for Namespace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
