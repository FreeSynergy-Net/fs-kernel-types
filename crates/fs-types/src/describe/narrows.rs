//! `FieldDescription::narrows`: the narrowing rule of an inherited field.
//!
//! Pattern: Specification – whether a child's line is an allowed narrowing of the inherited one. The rule lives in the
//! field object (Tell, don't ask); both sides are destructured WITHOUT `..`, so a field added later does not compile
//! here until it has a rule.

use super::{FieldDescription, Widening};

impl FieldDescription {
    /// Whether `self` (the child's restated line) is an allowed narrowing of `inherited` (same field name).
    /// Allowed: optional to required, editable to read-only, fewer choices, a target set to a smaller set, a target
    /// from "any" to one kind, fewer marks and mention targets, another label, a dimension added to a free measure. Everything else is a [`Widening`].
    ///
    /// # Errors
    /// The first widening found, in the order basic, multiple, read-only, required, choices, target, marks, targets, dimension.
    pub fn narrows(&self, inherited: &FieldDescription) -> Result<(), Widening> {
        let FieldDescription {
            name: _,
            basic,
            required,
            multiple,
            label: _,
            target,
            choices,
            read_only,
            marks,
            targets,
            dimension,
        } = self;
        let FieldDescription {
            name: _,
            basic: i_basic,
            required: i_required,
            multiple: i_multiple,
            label: _,
            target: i_target,
            choices: i_choices,
            read_only: i_read_only,
            marks: i_marks,
            targets: i_targets,
            dimension: i_dimension,
        } = inherited;
        if basic != i_basic {
            return Err(Widening::Basic);
        }
        if multiple != i_multiple {
            return Err(Widening::Multiple);
        }
        if *i_read_only && !read_only {
            return Err(Widening::ReadOnlyToEditable);
        }
        if *i_required && !required {
            return Err(Widening::RequiredToOptional);
        }
        if !choices.iter().all(|c| i_choices.contains(c)) {
            return Err(Widening::MoreChoices);
        }
        if !i_target.is_empty() && target != i_target {
            return Err(Widening::WiderTarget);
        }
        if !marks.names().all(|m| i_marks.admit(m).is_ok()) {
            return Err(Widening::MoreMarks);
        }
        if !targets.kinds().all(|t| i_targets.admit(t).is_ok()) {
            return Err(Widening::MoreTargets);
        }
        // A child may ADD a dimension to a free measure, never change or drop the inherited one.
        match (i_dimension, dimension) {
            (Some(_), None) => return Err(Widening::DimensionDropped),
            (Some(i), Some(d)) if i != d => return Err(Widening::DimensionChanged),
            _ => {}
        }
        Ok(())
    }
}
