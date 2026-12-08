//! The words of the basic types, once.
//!
//! Pattern: Value Object - the word of a [`BasicType`] is the enumerant of `types.capnp`; no consumer keeps a word table.

use crate::types_capnp::BasicType;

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
    ];

    /// The word of the schema (`multilineText`), for the outer edge; `unknown` for `Unknown`.
    #[must_use]
    pub fn word(self) -> &'static str {
        todo!("CV-1 body, after the trait review")
    }

    /// The kind of a word, the reverse of [`Self::word`]; `None` for `unknown` and every other word.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        todo!("CV-1 body, after the trait review: {word}")
    }
}
