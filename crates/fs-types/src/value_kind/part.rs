//! One part of a whole.
//!
//! Pattern: Value Object (the child entry of the Composite); a referred part is the Proxy of the reference names.

use super::{BasicKind, Canonical, Choices, Count, ValueKindName, Written};
use crate::describe::RecordProblem;
use crate::describe::admit_dimension;
use crate::types_capnp::BasicType;
use crate::{BasicRules, CheckedName, DimensionName, TypeProblem};

/// The longest name of a part, in bytes.
pub const PART_NAME_MAX: usize = 64;

/// Pattern: Value Object - the machine name of a part: lower camel case, `[a-z][A-Za-z0-9]*`, at most
/// [`PART_NAME_MAX`] bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartName {
    name: String,
}

impl CheckedName for PartName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > PART_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        if !first.is_ascii_lowercase() || !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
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

impl std::fmt::Display for PartName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// Pattern: Value Object - where the value of a part lives. A closed set of two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Held {
    /// The value is stored in this record (address, name).
    Inline,
    /// This record holds the id of a record of the kind's owner (home is a `Location` of the place module).
    Referred,
}

/// Pattern: Value Object - one part of a whole: its name, its kind, how many, where the value lives and, for a
/// `choice`, its list. The constructors hold: a list exactly for the kind `choice`; `Referred` only for `reference`
/// and for a whole. The part checks its values itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    name: PartName,
    kind: ValueKindName,
    count: Count,
    held: Held,
    choices: Option<Choices>,
    dimension: Option<DimensionName>,
}

impl Part {
    /// A part whose value is stored in the record.
    ///
    /// # Errors
    /// `Empty`: the kind is `choice`, which has no list here (use [`Self::choice`]).
    pub fn inline(name: PartName, kind: ValueKindName, count: Count) -> Result<Self, TypeProblem> {
        if kind.as_basic() == Some(BasicType::Choice) {
            return Err(TypeProblem::Empty);
        }
        Ok(Self {
            name,
            kind,
            count,
            held: Held::Inline,
            choices: None,
            dimension: None,
        })
    }

    /// A part of the kind `choice` with its list; `None` only if this crate had no kind `choice`.
    #[must_use]
    pub fn choice(name: PartName, count: Count, choices: Choices) -> Option<Self> {
        Some(Self {
            name,
            kind: ValueKindName::basic(BasicType::Choice)?,
            count,
            held: Held::Inline,
            choices: Some(choices),
            dimension: None,
        })
    }

    /// A part whose record holds the id of another record.
    ///
    /// # Errors
    /// `NotInList`: the kind is neither `reference` nor a whole.
    pub fn referred(
        name: PartName,
        kind: ValueKindName,
        count: Count,
    ) -> Result<Self, TypeProblem> {
        if kind
            .as_basic()
            .is_some_and(|basic| basic != BasicType::Reference)
        {
            return Err(TypeProblem::NotInList);
        }
        Ok(Self {
            name,
            kind,
            count,
            held: Held::Referred,
            choices: None,
            dimension: None,
        })
    }

    /// The name, unique in its whole.
    #[must_use]
    pub fn name(&self) -> &PartName {
        &self.name
    }

    /// The kind of each value.
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        &self.kind
    }

    /// How many values.
    #[must_use]
    pub fn count(&self) -> Count {
        self.count
    }

    /// Stored here or referred to.
    #[must_use]
    pub fn held(&self) -> Held {
        self.held
    }

    /// The list of a `choice`.
    #[must_use]
    pub fn choices(&self) -> Option<&Choices> {
        self.choices.as_ref()
    }

    /// Check one written value of this part (how many there are is [`Self::count`]).
    ///
    /// # Errors
    /// The first rule the text breaks: of the id for a referred part, of the basic type (with the part's list) for an
    /// inline leaf; `NotALeaf` for an inline whole.
    pub fn check(&self, written: &Written) -> Result<Canonical, TypeProblem> {
        let rule_of = match self.held {
            Held::Referred => Some(BasicType::Reference),
            Held::Inline => self.kind.as_basic(),
        };
        let list = self.choices.as_ref().map_or(&[][..], Choices::as_slice);
        rule_of
            .and_then(BasicKind::of)
            .ok_or(TypeProblem::NotALeaf)?
            .check_with(written, list)
    }

    /// The same part, its `measure` values bound to the dimension `dimension` (a field's `dimension`, carried over).
    ///
    /// # Errors
    /// `NotInList`: the part is not an inline `measure` (a dimension on any other part would be ignored silently).
    pub fn with_dimension(mut self, dimension: DimensionName) -> Result<Self, TypeProblem> {
        if self.held != Held::Inline || self.kind.as_basic() != Some(BasicType::Measure) {
            return Err(TypeProblem::NotInList);
        }
        self.dimension = Some(dimension);
        Ok(self)
    }

    /// The dimension the unit of a `measure` value must belong to; none = a free unit.
    #[must_use]
    pub fn dimension(&self) -> Option<&DimensionName> {
        self.dimension.as_ref()
    }

    /// Check one written value like [`Self::check`], and, for a `measure` part that declares a dimension, admit the unit
    /// through the registry on `rules` (the rule of `FieldDescription::check_typed`, same place: `admit_dimension`).
    ///
    /// # Errors
    /// The value's own problem; [`RecordProblem::DimensionUnknown`] or [`RecordProblem::WrongDimension`].
    pub fn check_typed(
        &self,
        rules: &BasicRules,
        written: &Written,
    ) -> Result<Canonical, RecordProblem> {
        let canonical = self.check(written).map_err(RecordProblem::Value)?;
        match (&self.dimension, self.kind.as_basic()) {
            (Some(name), Some(BasicType::Measure)) => {
                admit_dimension(rules, name, canonical.as_str()).map(|()| canonical)
            }
            _ => Ok(canonical),
        }
    }
}
