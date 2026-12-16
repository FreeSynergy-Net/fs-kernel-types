//! The four parts of a [`super::Presentation`] and the one separator, each a meaningful object (never a bare string).
//!
//! Pattern: Value Object – wrapped once at the edge of the display; the wrapper says what the text is for.

macro_rules! text_part {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Wraps text that is already in this form.
            #[must_use]
            pub fn new(text: impl Into<String>) -> Self {
                Self(text.into())
            }

            /// The text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

text_part!(
    /// What a reader sees: in the reader's language and pattern.
    DisplayText
);
text_part!(
    /// The canonical form (ISO 8601, RFC 8984, E.164 ...): what is stored and exchanged, equal for every reader.
    MachineForm
);
text_part!(
    /// Text that sorts, byte by byte, in the order of the values (not of the display).
    SortKey
);
text_part!(
    /// What a screen reader says: the long, unabbreviated reading.
    Reading
);

/// The mark between whole and fraction digits in the reader's language (`.`, `,`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecimalSeparator(char);

impl DecimalSeparator {
    /// The separator `mark`.
    #[must_use]
    pub fn new(mark: char) -> Self {
        Self(mark)
    }

    /// The point, the canonical separator.
    #[must_use]
    pub fn point() -> Self {
        Self('.')
    }

    /// The mark.
    #[must_use]
    pub fn mark(&self) -> char {
        self.0
    }
}
