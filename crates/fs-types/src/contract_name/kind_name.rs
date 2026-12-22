//! The name of a kind of object.
//!
//! Pattern: Value Object - the name of a kind, checked once. It is what a link routes by and what rights are asked about.
//! It is the name of the [`TypeDescription`](crate::TypeDescription) (`Person`; `object` in `commands.json`), NOT the first part
//! of a command key (`person` of `person.update`): that one belongs to the command key.

use super::CheckedName;
use crate::{TypeDescription, TypeProblem};

/// The longest name of a kind, in bytes.
pub const KIND_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a kind (`Person`, `Task`): 1 to [`KIND_NAME_MAX`] bytes of ASCII letters, digits, `-`, `_`,
/// `.`, the first a letter. Case counts. No `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KindName {
    name: String,
}

impl CheckedName for KindName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > KIND_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let inside = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
        if !first.is_ascii_alphabetic() || !text.bytes().all(inside) {
            return Err(TypeProblem::Character);
        }
        Ok(Self {
            name: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl KindName {
    /// The one spelling of the base kind every kind extends (`extends = ["Object"]`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn object() -> Self {
        Self::parse("Object").expect("`Object` is a valid kind name")
    }
}

impl KindName {
    /// The one spelling of the base kind of creative works (`extends = ["CreativeWork"]`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn creative_work() -> Self {
        Self::parse("CreativeWork").expect("`CreativeWork` is a valid kind name")
    }

    /// The base kind of written documents (AS2 `Document`, extends `CreativeWork`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn document() -> Self {
        Self::parse("Document").expect("`Document` is a valid kind name")
    }

    /// The base kind of pages (AS2 `Page`, extends `Document`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn page() -> Self {
        Self::parse("Page").expect("`Page` is a valid kind name")
    }
}

impl KindName {
    /// The base kind of media objects (schema.org `MediaObject`, extends `CreativeWork`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn media_object() -> Self {
        Self::parse("MediaObject").expect("`MediaObject` is a valid kind name")
    }

    /// The kind of image media objects (schema.org `ImageObject`, extends `MediaObject`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn image_object() -> Self {
        Self::parse("ImageObject").expect("`ImageObject` is a valid kind name")
    }

    /// The kind of audio media objects (schema.org `AudioObject`, extends `MediaObject`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn audio_object() -> Self {
        Self::parse("AudioObject").expect("`AudioObject` is a valid kind name")
    }

    /// The kind of video media objects (schema.org `VideoObject`, extends `MediaObject`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn video_object() -> Self {
        Self::parse("VideoObject").expect("`VideoObject` is a valid kind name")
    }
}

impl KindName {
    /// The base kind of what a resource, an intent or a recipe line names (`ValueFlows` `ResourceSpecification`, extends
    /// `Object`); `Product` and `ProductGroup` are kinds of it.
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn resource_specification() -> Self {
        Self::parse("ResourceSpecification").expect("`ResourceSpecification` is a valid kind name")
    }
}

impl KindName {
    /// The one spelling of the base kind of every profile sort (`extends = ["Profile"]`).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn profile() -> Self {
        Self::parse("Profile").expect("`Profile` is a valid kind name")
    }
}

impl std::fmt::Display for KindName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl TypeDescription {
    /// The name of this type as the name of a kind of object. A description a [`TypeRegistry`](crate::TypeRegistry) admitted
    /// always has one.
    ///
    /// # Errors
    /// What [`KindName`] refuses (the field `name` is plain text until fs-types 0.2).
    pub fn kind_name(&self) -> Result<KindName, TypeProblem> {
        KindName::parse(&self.name)
    }
}

impl KindName {
    /// The base kind of collections (AS2 `Collection`, extends `Object`); its items are served by the function set `items@1`.
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn collection() -> Self {
        Self::parse("Collection").expect("`Collection` is a valid kind name")
    }

    /// The base kind of ordered collections (AS2 `OrderedCollection`, extends `Collection`); joins `ordering@1`.
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn ordered_collection() -> Self {
        Self::parse("OrderedCollection").expect("`OrderedCollection` is a valid kind name")
    }

    /// The kind of plain lists (extends `OrderedCollection`; items of any kind).
    ///
    /// # Panics
    /// Never: the word is a valid kind name.
    #[must_use]
    pub fn list() -> Self {
        Self::parse("List").expect("`List` is a valid kind name")
    }
}
