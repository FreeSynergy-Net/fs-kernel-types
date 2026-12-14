//! The edit of a field whose value is a whole, and the one changed field that is a leaf or a whole.
//!
//! Pattern: Command - told to the owner of the record. `FieldEdit` stays the edit of a leaf (Strangler Fig: old
//! callers keep it, new code takes [`FieldChange`]).

use super::{FieldDescription, FieldEdit, RecordIssue, RecordProblem, WholeValue};
use crate::value_kind::{PartName, ValueKind, ValueKindName};
use crate::{BasicRules, CheckedName, Piece};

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

    /// The dimension rule of the parts, told after [`Self::check`]: every inline `measure` leaf of a part that declares a
    /// dimension is admitted through the registry on `rules` (`Part::check_typed`). Findings are at `<field>/<part>`.
    pub(crate) fn admit_dimensions(
        &self,
        rules: &BasicRules,
        kinds: &dyn WholeChecks,
    ) -> Vec<RecordIssue> {
        let (Some(value), Some(kind)) = (&self.value, kinds.find(&self.kind)) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for part in kind.parts().iter().filter(|p| p.dimension().is_some()) {
            let Some(given) = value.parts().iter().find(|v| v.name() == part.name()) else {
                continue;
            };
            let at = format!(
                "{}/{}",
                self.path.field_name().as_str(),
                part.name().as_str()
            );
            for (i, piece) in given.pieces().iter().enumerate() {
                if let Piece::Leaf(written) = piece
                    && let Err(problem) = part.check_typed(rules, written)
                {
                    found.push(RecordIssue::new(&at, i, problem));
                }
            }
        }
        found
    }

    /// Check the edit against its field and return it with the value in canonical form. Refused as for a `FieldEdit`
    /// (read only, required but cleared, another kind than the field's), for a kind nobody can check and for a part the
    /// kind does not have.
    ///
    /// # Errors
    /// Every finding, by path.
    pub fn check(
        &self,
        field: &FieldDescription,
        kinds: &dyn WholeChecks,
    ) -> Result<Self, Vec<RecordIssue>> {
        let name = self.path.field_name().as_str();
        let refused = |problem| vec![RecordIssue::new(name, 0, problem)];
        if field.name != name {
            return Err(refused(RecordProblem::UnknownField));
        }
        if field.read_only {
            return Err(refused(RecordProblem::ReadOnly));
        }
        if field.whole_kind().as_ref() != Some(&self.kind) {
            return Err(refused(RecordProblem::WrongType));
        }
        let Some(kind) = kinds.find(&self.kind) else {
            return Err(refused(RecordProblem::WrongType));
        };
        let Some(value) = &self.value else {
            return if field.required {
                Err(refused(RecordProblem::Missing))
            } else {
                Ok(self.clone())
            };
        };
        let unknown: Vec<RecordIssue> = value
            .parts()
            .iter()
            .filter(|v| !kind.parts().iter().any(|p| p.name() == v.name()))
            .map(|v| {
                let at = format!("{name}/{}", v.name().as_str());
                RecordIssue::new(&at, 0, RecordProblem::UnknownField)
            })
            .collect();
        if !unknown.is_empty() {
            return Err(unknown);
        }
        let checked = kind.check_whole(value, field)?;
        Ok(Self::set(self.path.clone(), self.kind.clone(), checked))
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
