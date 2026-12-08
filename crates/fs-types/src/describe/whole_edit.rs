//! The edit of a field whose value is a whole, and the one changed field that is a leaf or a whole.
//!
//! Pattern: Command - told to the owner of the record. `FieldEdit` stays the edit of a leaf (Strangler Fig: old
//! callers keep it, new code takes [`FieldChange`]).

use super::{FieldDescription, FieldEdit, RecordIssue, WholeValue};
use crate::types_capnp::{field_change, whole_edit};
use crate::value_kind::{PartName, ValueKind, ValueKindName};

/// Pattern: Value Object - which field of a record. Today a field of the description only (a `FieldEdit` check refuses
/// deeper paths); deeper steps are added here without changing a signature.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FieldPath {
    field: PartName,
}

impl FieldPath {
    /// The field `name` of the record.
    #[must_use]
    pub fn field(name: PartName) -> Self {
        Self { field: name }
    }

    /// The field of the description the path starts at.
    #[must_use]
    pub fn field_name(&self) -> &PartName {
        &self.field
    }
}

/// Pattern: Strategy - a whole kind that checks its own value, told what the field allows (marks, targets). The owner
/// of the kind implements it (`InlineText`: the text module).
pub trait ChecksWhole: ValueKind {
    /// The value in canonical form.
    ///
    /// # Errors
    /// Every finding, by path.
    fn check_whole(
        &self,
        value: &WholeValue,
        field: &FieldDescription,
    ) -> Result<WholeValue, Vec<RecordIssue>>;
}

/// Pattern: Registry - the whole kinds that can check a value, by name. A name it does not know answers `None`, and an
/// edit of that kind is refused (fail closed).
pub trait WholeChecks: Send + Sync {
    /// The kind called `name`.
    fn find(&self, name: &ValueKindName) -> Option<&dyn ChecksWhole>;
}

/// Pattern: Command - the edit of one field whose value is a whole kind, told to its owner. No value = clear.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WholeEdit {
    path: FieldPath,
    kind: ValueKindName,
    value: Option<WholeValue>,
}

impl WholeEdit {
    /// Replace the value of the field.
    #[must_use]
    pub fn set(path: FieldPath, kind: ValueKindName, value: WholeValue) -> Self {
        Self {
            path,
            kind,
            value: Some(value),
        }
    }

    /// Clear the field.
    #[must_use]
    pub fn clear(path: FieldPath, kind: ValueKindName) -> Self {
        Self {
            path,
            kind,
            value: None,
        }
    }

    /// Which field.
    #[must_use]
    pub fn path(&self) -> &FieldPath {
        &self.path
    }

    /// The whole kind of the value.
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        &self.kind
    }

    /// The new value; `None` = clear.
    #[must_use]
    pub fn value(&self) -> Option<&WholeValue> {
        self.value.as_ref()
    }

    /// Check the edit against its field and return it with the value in canonical form. Refused as for a `FieldEdit`
    /// (read only, required but cleared, another kind than the field's) and for a kind nobody can check.
    ///
    /// # Errors
    /// Every finding, by path.
    pub fn check(
        &self,
        _field: &FieldDescription,
        _kinds: &dyn WholeChecks,
    ) -> Result<Self, Vec<RecordIssue>> {
        todo!("MT-1a")
    }

    /// Write into a builder.
    pub fn write(&self, _builder: whole_edit::Builder<'_>) {
        todo!("MT-1a")
    }

    /// Read from a reader.
    ///
    /// # Errors
    /// A damaged message, a bad name or a value nested too deep.
    pub fn read(_reader: whole_edit::Reader<'_>) -> capnp::Result<Self> {
        todo!("MT-1a")
    }
}

/// Pattern: Command (the two kinds of one changed field). The cut calls it `Edit`; that name is taken by the list of
/// `FieldEdit`s.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldChange {
    /// A field of basic values.
    Leaf(FieldEdit),
    /// A field whose value is a whole.
    Whole(WholeEdit),
}

impl FieldChange {
    /// Write into a builder.
    pub fn write(&self, _builder: field_change::Builder<'_>) {
        todo!("MT-1a")
    }

    /// Read from a reader.
    ///
    /// # Errors
    /// A damaged message, or a union member this version does not know.
    pub fn read(_reader: field_change::Reader<'_>) -> capnp::Result<Self> {
        todo!("MT-1a")
    }
}

impl From<FieldEdit> for FieldChange {
    fn from(edit: FieldEdit) -> Self {
        Self::Leaf(edit)
    }
}

impl From<WholeEdit> for FieldChange {
    fn from(edit: WholeEdit) -> Self {
        Self::Whole(edit)
    }
}
