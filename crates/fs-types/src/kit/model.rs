//! `Kit` and `KitField`: the `const` description of one field group.
//!
//! Pattern: Value Object (with a compile-time Builder) – `KitField::new(..).required().since(2)`, `Kit::new(..)`.
//! `Kit::new` is a `const fn` that checks the shape, so a wrong kit does not compile when it is a `const`.

use crate::types_capnp::BasicType;

/// One field of a kit.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct KitField {
    /// `snake_case`; becomes the column suffix `<prefix>_<name>`.
    pub name: &'static str,
    /// The basic type of the field (ADR 0066 section 1).
    pub basic: BasicType,
    /// Required by the kit's form (not by the use of the kit).
    pub required: bool,
    /// Only for [`BasicType::Choice`]: the allowed words; otherwise empty.
    pub choices: &'static [&'static str],
    /// The standard with section, as a URI.
    pub standard: &'static str,
    /// The kit version in which the field was appended (the first is 1).
    pub since: u16,
    /// The program sets it itself: shown, never edited (carried to `FieldDescription::read_only`).
    pub read_only: bool,
    /// Translation key of the label (`coding.md` section 2a); empty = none (a storage-only kit needs none).
    pub label: &'static str,
    /// Only for [`BasicType::Measure`]: the name of the dimension the unit must belong to (carried to
    /// `FieldDescription::dimension`); empty = a free unit.
    pub dimension: &'static str,
}

impl KitField {
    /// An optional field of version 1.
    #[must_use]
    pub const fn new(name: &'static str, basic: BasicType, standard: &'static str) -> Self {
        Self {
            name,
            basic,
            required: false,
            choices: &[],
            standard,
            since: 1,
            read_only: false,
            label: "",
            dimension: "",
        }
    }

    /// The dimension a `measure` field's unit belongs to (`amount-of-information`, `pixel-count`): the NAME of an entry that the
    /// rules' dimension registry holds as data.
    #[must_use]
    pub const fn dimension(mut self, dimension: &'static str) -> Self {
        self.dimension = dimension;
        self
    }

    /// The program sets the value itself; shown, never edited.
    #[must_use]
    pub const fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// The translation key of the label.
    #[must_use]
    pub const fn label(mut self, key: &'static str) -> Self {
        self.label = key;
        self
    }

    /// The kit's form needs a value.
    #[must_use]
    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// The allowed words of a [`BasicType::Choice`] field.
    #[must_use]
    pub const fn choices(mut self, choices: &'static [&'static str]) -> Self {
        self.choices = choices;
        self
    }

    /// The kit version that appended this field.
    #[must_use]
    pub const fn since(mut self, version: u16) -> Self {
        self.since = version;
        self
    }
}

/// A group of fields every program uses the same way.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Kit {
    /// `snake_case` name: `person_ref`, `wall_time`, `measure`.
    pub name: &'static str,
    /// The standard the kit follows, as a URI.
    pub standard: &'static str,
    /// The media type of the kit as a whole (ADR 0098).
    pub media_type: &'static str,
    /// The fields, in column order; only ever appended.
    pub fields: &'static [KitField],
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn snake_case(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !b[0].is_ascii_lowercase() || b[b.len() - 1] == b'_' {
        return false;
    }
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let ok = c.is_ascii_lowercase() || c.is_ascii_digit() || (c == b'_' && b[i - 1] != b'_');
        if !ok {
            return false;
        }
        i += 1;
    }
    true
}

impl Kit {
    /// A kit; the shape is checked (in a `const`, at compile time).
    ///
    /// # Panics
    /// Names empty, not `snake_case` or not unique; `since` below 1 or falling; a field with `since` above 1 that is
    /// required (an appended column is always nullable); `choices` present exactly when the type is a choice.
    #[must_use]
    pub const fn new(
        name: &'static str,
        standard: &'static str,
        media_type: &'static str,
        fields: &'static [KitField],
    ) -> Self {
        assert!(snake_case(name), "kit name must be snake_case");
        assert!(!fields.is_empty(), "a kit needs fields");
        let mut i = 0;
        while i < fields.len() {
            let f = &fields[i];
            assert!(snake_case(f.name), "field name must be snake_case");
            assert!(f.since >= 1, "since starts at 1");
            assert!(
                f.since == 1 || !f.required,
                "an appended field must not be required"
            );
            let is_choice = f.basic as u16 == BasicType::Choice as u16;
            let has_words = !f.choices.is_empty();
            assert!(is_choice == has_words, "choices exactly for a choice field");
            assert!(
                f.dimension.is_empty() || f.basic as u16 == BasicType::Measure as u16,
                "a dimension only for a measure field"
            );
            if i > 0 {
                assert!(fields[i - 1].since <= f.since, "since never falls");
            }
            let mut j = 0;
            while j < i {
                assert!(!same(fields[j].name, f.name), "field names must be unique");
                j += 1;
            }
            i += 1;
        }
        Self {
            name,
            standard,
            media_type,
            fields,
        }
    }

    /// The newest version of the kit (the largest `since`).
    #[must_use]
    pub const fn version(&self) -> u16 {
        self.fields[self.fields.len() - 1].since
    }

    /// How many fields the kit has up to and including version `upto`.
    #[must_use]
    pub const fn count(&self, upto: u16) -> usize {
        let mut n = 0;
        while n < self.fields.len() && self.fields[n].since <= upto {
            n += 1;
        }
        n
    }
}
