//! The changes to one record, leaves and wholes together.
//!
//! Pattern: Composite of Commands (Strangler Fig beside [`Edit`], whose public `fields` cannot take a second list
//! without a break). On the wire it is the same `Edit` struct: leaves in `fields`, wholes in `changes`.

use std::collections::BTreeSet;

use super::edit_wire::{read_field_edit, write_field_edit};
use super::{Edit, FieldChange, RecordIssue, RecordProblem, TypeDescription, WholeChecks};
use crate::types_capnp::edit;
use crate::{BasicRules, CheckedName};

fn len(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn path_of(change: &FieldChange) -> Vec<String> {
    match change {
        FieldChange::Leaf(leaf) => leaf.path.clone(),
        FieldChange::Whole(whole) => vec![whole.path().field_name().as_str().to_owned()],
    }
}

/// Pattern: Composite of Commands - at most one change per path, across leaves and wholes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordEdit {
    changes: Vec<FieldChange>,
}

impl RecordEdit {
    /// An edit that changes nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// With one more changed field.
    #[must_use]
    pub fn change(mut self, change: impl Into<FieldChange>) -> Self {
        self.changes.push(change.into());
        self
    }

    /// The changed fields.
    pub fn changes(&self) -> impl Iterator<Item = FieldChange> + '_ {
        self.changes.iter().cloned()
    }

    /// Check every change against the description and return the edit with every value in canonical form.
    ///
    /// # Errors
    /// Every finding, by path.
    pub fn check(
        &self,
        description: &TypeDescription,
        rules: &BasicRules,
        kinds: &dyn WholeChecks,
    ) -> Result<Self, Vec<RecordIssue>> {
        let mut seen = BTreeSet::new();
        let mut issues = Vec::new();
        let mut out = Self::new();
        for change in &self.changes {
            let path = path_of(change);
            let name = path.join("/");
            if !seen.insert(path) {
                issues.push(RecordIssue::new(&name, 0, RecordProblem::DuplicatePath));
                continue;
            }
            let checked = match change {
                FieldChange::Leaf(leaf) => Edit {
                    fields: vec![leaf.clone()],
                }
                .check(description, rules)
                .map(|e| {
                    e.fields
                        .into_iter()
                        .map(FieldChange::Leaf)
                        .collect::<Vec<_>>()
                }),
                FieldChange::Whole(whole) => match description.find_field(&name) {
                    Some(field) => whole.check(field, kinds).and_then(|w| {
                        let found = w.admit_dimensions(rules, kinds);
                        if found.is_empty() {
                            Ok(vec![FieldChange::Whole(w)])
                        } else {
                            Err(found)
                        }
                    }),
                    None => Err(vec![RecordIssue::new(
                        &name,
                        0,
                        RecordProblem::UnknownField,
                    )]),
                },
            };
            match checked {
                Ok(done) => out.changes.extend(done),
                Err(found) => issues.extend(found),
            }
        }
        if issues.is_empty() {
            Ok(out)
        } else {
            Err(issues)
        }
    }

    /// Write into a builder.
    pub fn write(&self, mut builder: edit::Builder<'_>) {
        let leaves: Vec<_> = self
            .changes
            .iter()
            .filter_map(|c| match c {
                FieldChange::Leaf(leaf) => Some(leaf),
                FieldChange::Whole(_) => None,
            })
            .collect();
        let mut fields = builder.reborrow().init_fields(len(leaves.len()));
        for (i, leaf) in (0..).zip(&leaves) {
            write_field_edit(leaf, fields.reborrow().get(i));
        }
        let wholes: Vec<&FieldChange> = self
            .changes
            .iter()
            .filter(|c| matches!(c, FieldChange::Whole(_)))
            .collect();
        let mut changes = builder.init_changes(len(wholes.len()));
        for (i, whole) in (0..).zip(wholes) {
            whole.write(changes.reborrow().get(i));
        }
    }

    /// Read from a reader: the leaves of `fields` first, then `changes`.
    ///
    /// # Errors
    /// A damaged message or a change this version does not know.
    pub fn read(reader: edit::Reader<'_>) -> capnp::Result<Self> {
        let mut changes = Vec::new();
        for leaf in reader.get_fields()? {
            changes.push(FieldChange::Leaf(read_field_edit(leaf)?));
        }
        for change in reader.get_changes()? {
            changes.push(FieldChange::read(change)?);
        }
        Ok(Self { changes })
    }
}

impl From<Edit> for RecordEdit {
    fn from(edit: Edit) -> Self {
        Self {
            changes: edit.fields.into_iter().map(FieldChange::Leaf).collect(),
        }
    }
}
