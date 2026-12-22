//! The words of the basic types, once: the schema.
//!
//! Pattern: Value Object - the word of a [`BasicType`] is the enumerant of `types.capnp`, read from the schema that is
//! generated into this crate; no word table is written by hand and no consumer keeps one.

use capnp::introspect::{Introspect, TypeVariant};
use capnp::schema::EnumSchema;

use crate::types_capnp::BasicType;

/// The enumerant of the schema at `number`.
fn enumerant_word(number: u16) -> Option<&'static str> {
    let TypeVariant::Enum(raw) = BasicType::introspect().which() else {
        return None;
    };
    let enumerants = EnumSchema::new(raw).get_enumerants().ok()?;
    if number >= enumerants.len() {
        return None;
    }
    enumerants
        .get(number)
        .get_proto()
        .get_name()
        .ok()?
        .to_str()
        .ok()
}

impl BasicType {
    /// Every kind this version knows, in the order of the schema, without `Unknown`.
    pub const ALL: &'static [Self] = &[
        Self::Text,
        Self::MultilineText,
        Self::Email,
        Self::Phone,
        Self::Name,
        Self::Address,
        Self::Place,
        Self::Date,
        Self::DateTime,
        Self::Language,
        Self::Link,
        Self::Image,
        Self::Key,
        Self::Choice,
        Self::Keywords,
        Self::Reference,
        Self::Integer,
        Self::Duration,
        Self::Flag,
        Self::Whole,
        Self::Time,
        Self::Color,
        Self::TimeZone,
        Self::LocalDateTime,
        Self::ObjectId,
        Self::InlineText,
        Self::Measure,
        Self::MediaType,
        Self::Gtin,
        Self::Secret,
        Self::Line,
        Self::Prose,
    ];

    /// The word of the schema (`multilineText`); `unknown` for `Unknown`. Edge only (wire, file); inside use
    /// [`ValueKindName`](super::ValueKindName).
    #[must_use]
    pub fn word(self) -> &'static str {
        enumerant_word(self.into()).unwrap_or("unknown")
    }

    /// The kind of a word, the reverse of [`Self::word`]; `None` for `unknown` and every other word. Edge only; inside
    /// use [`ValueKindName`](super::ValueKindName).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.word() == word)
    }
}
