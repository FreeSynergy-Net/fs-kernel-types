//! The name of a workflow.
//!
//! Pattern: Value Object - the name of a workflow, checked once. It is the KEY (`object.create.direct`, `ff-and-tag`), not the
//! title a person reads; an alias (an old name) is the same type.

use super::CheckedName;
use crate::TypeProblem;

/// The longest name of a workflow, in bytes.
pub const WORKFLOW_NAME_MAX: usize = 64;

/// Pattern: Value Object - the name of a workflow: 1 to [`WORKFLOW_NAME_MAX`] bytes of lower-case ASCII letters and digits
/// joined by single `-` or `.`, the first a letter, no separator at either end, none doubled or next to another. Both the
/// hyphen form (`object-create-direct`, every name the old fs-workflow type took) and the dotted form (`object.create.direct`)
/// are names. Case counts. No `Default`: there is no empty workflow name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorkflowName {
    name: String,
}

impl CheckedName for WorkflowName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some(first) = text.bytes().next() else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > WORKFLOW_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let separator = |b: u8| matches!(b, b'-' | b'.');
        let word = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        let last = text.bytes().next_back().unwrap_or(b'a');
        let doubled = text
            .as_bytes()
            .windows(2)
            .any(|w| separator(w[0]) && separator(w[1]));
        if !first.is_ascii_lowercase()
            || !text.bytes().all(|b| word(b) || separator(b))
            || separator(last)
            || doubled
        {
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

impl std::fmt::Display for WorkflowName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
