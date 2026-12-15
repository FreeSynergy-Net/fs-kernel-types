//! `DescriptionProblem`: why a type description cannot be accepted.
//!
//! Pattern: Value object — a code with the name it is about; for the author of the description (a developer), so the
//! name travels with it and no translation is needed.

use super::Widening;
use crate::{KindName, PartName};

/// A defect in a type description.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DescriptionProblem {
    /// The type, field or command has no name.
    EmptyName,
    /// A name that is not lower camel case (fields, commands) or upper camel case (types).
    BadName(String),
    /// The type names no standard it follows.
    NoStandard(String),
    /// The standard of the type is not one line of at most [`STANDARD_NAME_MAX`](crate::value_kind::STANDARD_NAME_MAX) bytes.
    BadStandard(String),
    /// A field name longer than [`PART_NAME_MAX`](crate::value_kind::PART_NAME_MAX) bytes.
    NameTooLong(String),
    /// The type names no owner program.
    EmptyProgram,
    /// A label that is empty or not a translation key (`a.b-c`, lower case).
    BadLabel(String),
    /// Two fields (or inputs, results) with one name, or two commands.
    Duplicate(String),
    /// A `choice` field with no keys.
    NoChoices(String),
    /// Keys on a field that is not a `choice`.
    ChoicesOnNonChoice(String),
    /// A choice key that is not a lower-case key (`a`, `in-process`) and so can neither be typed back after trimming nor
    /// carry a label key `<label>.<key>`.
    BadChoice(String),
    /// Two equal keys in one list of choices.
    DuplicateChoice(String),
    /// A `target` on a field that is not a `reference`.
    TargetOnNonReference(String),
    /// A `dimension` on a field that is not a `measure`.
    DimensionOnNonMeasure(String),
    /// A command of kind `change` with input fields: its input is an `Edit` and nothing else.
    ChangeWithInput(String),
    /// A command of kind `unknown`.
    UnknownCommandKind(String),
    /// A type of this name is already registered.
    TypeExists(String),
    /// A kind names a parent that is neither in the batch, nor in the registry, nor published.
    UnknownParent {
        /// The kind that names the parent.
        kind: KindName,
        /// The parent that is not there.
        parent: KindName,
    },
    /// A kind takes a second parent below a kind that allows one parent only (data: its lineage marker).
    SecondParent {
        /// The kind with two or more parents.
        kind: KindName,
        /// The kind that allows one parent only (the parent that carries the marker, or the kind itself).
        under: KindName,
    },
    /// Kinds that extend each other in a circle; the path, the first kind is also the last.
    Cycle(Vec<KindName>),
    /// Two parents bring one field that is not identical, and the kind does not restate it.
    ParentsDisagree {
        /// The kind with the two parents.
        kind: KindName,
        /// The field they disagree about.
        field: PartName,
        /// The first parent that brings it.
        first: KindName,
        /// The second parent, with another version.
        second: KindName,
    },
    /// Two parents bring one command that is not identical (after rebinding to the kind).
    CommandsDisagree {
        /// The kind with the two parents.
        kind: KindName,
        /// The command they disagree about.
        command: PartName,
        /// The first parent that brings it.
        first: KindName,
        /// The second parent, with another version.
        second: KindName,
    },
    /// A kind restates an inherited field and widens it.
    NotNarrowing {
        /// The kind that restates the field.
        kind: KindName,
        /// The field.
        field: PartName,
        /// What it widens.
        widening: Widening,
    },
    /// A kind has a command with the name of an inherited one: commands come from the parents, never overridden.
    CommandRedefined {
        /// The kind.
        kind: KindName,
        /// The command (its name is lower camel case, so a `PartName`).
        command: PartName,
    },
}

impl DescriptionProblem {
    /// A stable code for logs and tests.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyName => "empty-name",
            Self::BadName(_) => "bad-name",
            Self::NoStandard(_) => "no-standard",
            Self::BadStandard(_) => "bad-standard",
            Self::NameTooLong(_) => "name-too-long",
            Self::EmptyProgram => "empty-program",
            Self::BadLabel(_) => "bad-label",
            Self::Duplicate(_) => "duplicate",
            Self::NoChoices(_) => "no-choices",
            Self::ChoicesOnNonChoice(_) => "choices-on-non-choice",
            Self::BadChoice(_) => "bad-choice",
            Self::DuplicateChoice(_) => "duplicate-choice",
            Self::TargetOnNonReference(_) => "target-on-non-reference",
            Self::DimensionOnNonMeasure(_) => "dimension-on-non-measure",
            Self::ChangeWithInput(_) => "change-with-input",
            Self::UnknownCommandKind(_) => "unknown-command-kind",
            Self::TypeExists(_) => "type-exists",
            Self::UnknownParent { .. } => "unknown-parent",
            Self::SecondParent { .. } => "second-parent",
            Self::Cycle(_) => "cycle",
            Self::ParentsDisagree { .. } => "parents-disagree",
            Self::CommandsDisagree { .. } => "commands-disagree",
            Self::NotNarrowing { .. } => "not-narrowing",
            Self::CommandRedefined { .. } => "command-redefined",
        }
    }
}

impl std::fmt::Display for DescriptionProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyName | Self::EmptyProgram => write!(f, "{}", self.code()),
            Self::NoStandard(n)
            | Self::BadStandard(n)
            | Self::NameTooLong(n)
            | Self::BadName(n)
            | Self::BadLabel(n)
            | Self::Duplicate(n)
            | Self::NoChoices(n)
            | Self::ChoicesOnNonChoice(n)
            | Self::BadChoice(n)
            | Self::DuplicateChoice(n)
            | Self::TargetOnNonReference(n)
            | Self::DimensionOnNonMeasure(n)
            | Self::ChangeWithInput(n)
            | Self::UnknownCommandKind(n)
            | Self::TypeExists(n) => write!(f, "{}: {n}", self.code()),
            Self::UnknownParent { kind, parent } => {
                write!(f, "{}: {kind} extends {parent}", self.code())
            }
            Self::SecondParent { kind, under } => {
                write!(f, "{}: {kind} under {under}", self.code())
            }
            Self::Cycle(path) => {
                write!(f, "{}: ", self.code())?;
                for (i, k) in path.iter().enumerate() {
                    if i > 0 {
                        f.write_str(" -> ")?;
                    }
                    write!(f, "{k}")?;
                }
                Ok(())
            }
            Self::ParentsDisagree {
                kind,
                field,
                first,
                second,
            } => {
                write!(f, "{}: {kind}.{field} ({first} / {second})", self.code())
            }
            Self::CommandsDisagree {
                kind,
                command,
                first,
                second,
            } => {
                write!(f, "{}: {kind}.{command} ({first} / {second})", self.code())
            }
            Self::NotNarrowing {
                kind,
                field,
                widening,
            } => {
                write!(f, "{}: {kind}.{field} ({})", self.code(), widening.code())
            }
            Self::CommandRedefined { kind, command } => {
                write!(f, "{}: {kind}.{command}", self.code())
            }
        }
    }
}

impl std::error::Error for DescriptionProblem {}
