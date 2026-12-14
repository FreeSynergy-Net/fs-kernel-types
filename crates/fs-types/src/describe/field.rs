//! `FieldDescription`: one field of a data type, or one input or result of a command.
//!
//! Pattern: Builder (`coding.md` §2) — `FieldDescription::new("emails", BasicType::Email).multiple().label("person.emails")`.

use super::{AllowedMarks, Targets};
use crate::types_capnp::BasicType;
use crate::{DimensionName, ValueKindName};

/// One field. Mirrors `FieldDescription` of `types.capnp`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldDescription {
    /// Machine name, lower camel case, unique in its type or command.
    pub name: String,
    /// The basic type of each value.
    pub basic: BasicType,
    /// A value is needed.
    pub required: bool,
    /// More than one value is allowed.
    pub multiple: bool,
    /// Translation key (`coding.md` §2a), never a sentence.
    pub label: String,
    /// For a `reference`: the data type referred to; empty = any.
    pub target: String,
    /// For a `choice`: the allowed keys.
    pub choices: Vec<String>,
    /// The program sets it itself (uid, created ...): shown, never edited. An `Edit` naming it is refused.
    pub read_only: bool,
    /// For an `inlineText`: the mark kinds allowed; empty = plain text only.
    pub marks: AllowedMarks,
    /// For an `inlineText` that allows mentions: the data types that may be mentioned.
    pub targets: Targets,
    /// For a `measure`: the dimension its unit belongs to; none = a free unit (parsed against the unit lists only).
    pub dimension: Option<DimensionName>,
}

impl FieldDescription {
    /// A field that is optional, single, with no label yet.
    #[must_use]
    pub fn new(name: &str, basic: BasicType) -> Self {
        Self {
            name: name.to_owned(),
            basic,
            required: false,
            multiple: false,
            label: String::new(),
            target: String::new(),
            choices: Vec::new(),
            read_only: false,
            marks: AllowedMarks::default(),
            targets: Targets::default(),
            dimension: None,
        }
    }

    /// The whole kind of the value, when the basic word names a whole: such a field is edited by a `WholeEdit` only.
    pub(crate) fn whole_kind(&self) -> Option<ValueKindName> {
        (self.basic == BasicType::InlineText).then(ValueKindName::inline_text)
    }

    /// A value is needed.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Several values are allowed.
    #[must_use]
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// The program sets it itself; shown, never edited.
    #[must_use]
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }

    /// The translation key of the label.
    #[must_use]
    pub fn label(mut self, key: &str) -> Self {
        key.clone_into(&mut self.label);
        self
    }

    /// The data type a `reference` points to.
    #[must_use]
    pub fn target(mut self, data_type: &str) -> Self {
        data_type.clone_into(&mut self.target);
        self
    }

    /// The mark kinds an `inlineText` allows.
    #[must_use]
    pub fn marks(mut self, marks: AllowedMarks) -> Self {
        self.marks = marks;
        self
    }

    /// The data types an `inlineText` may mention.
    #[must_use]
    pub fn targets(mut self, targets: Targets) -> Self {
        self.targets = targets;
        self
    }

    /// The dimension the unit of a `measure` belongs to.
    #[must_use]
    pub fn dimension(mut self, dimension: DimensionName) -> Self {
        self.dimension = Some(dimension);
        self
    }

    /// The allowed keys of a `choice`.
    #[must_use]
    pub fn choices(mut self, keys: &[&str]) -> Self {
        self.choices = keys.iter().map(|k| (*k).to_owned()).collect();
        self
    }
}
