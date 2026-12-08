//! What an `inlineText` field allows: mark kinds and mention targets. Data of the field, not code.
//!
//! Pattern: Specification - the field's list is told a name and says whether it may stand in the field.

use crate::contract_name::MarkName;
use crate::{TypeProblem, ValueKindName};

/// Pattern: Specification - the mark kinds an `inlineText` field allows, in the order written, each once. Empty (the
/// default) means plain text only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AllowedMarks(Vec<MarkName>);

impl AllowedMarks {
    /// The list of these mark kinds.
    #[must_use]
    pub fn of(names: impl IntoIterator<Item = MarkName>) -> Self {
        let mut once: Vec<MarkName> = Vec::new();
        for name in names {
            if !once.contains(&name) {
                once.push(name);
            }
        }
        Self(once)
    }

    /// The names, in the order written.
    pub fn names(&self) -> impl ExactSizeIterator<Item = &MarkName> {
        self.0.iter()
    }

    /// Whether a mark of this kind may stand in the field.
    ///
    /// # Errors
    /// `NotInList`: the field does not list it.
    pub fn admit(&self, name: &MarkName) -> Result<(), TypeProblem> {
        self.0
            .contains(name)
            .then_some(())
            .ok_or(TypeProblem::NotInList)
    }
}

/// Pattern: Specification - the kinds of record a field may mention, in the order written, each once. Empty (the
/// default) means no mention.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Targets(Vec<ValueKindName>);

impl Targets {
    /// The list of these kinds.
    ///
    /// # Errors
    /// `NotInList`: a kind is a basic type; only a kind of record can be mentioned.
    pub fn of(kinds: impl IntoIterator<Item = ValueKindName>) -> Result<Self, TypeProblem> {
        let mut once: Vec<ValueKindName> = Vec::new();
        for kind in kinds {
            if kind.as_whole().is_none() {
                return Err(TypeProblem::NotInList);
            }
            if !once.contains(&kind) {
                once.push(kind);
            }
        }
        Ok(Self(once))
    }

    /// The kinds, in the order written.
    pub fn kinds(&self) -> impl ExactSizeIterator<Item = &ValueKindName> {
        self.0.iter()
    }

    /// Whether a record of this kind may be mentioned in the field.
    ///
    /// # Errors
    /// `NotInList`: the field does not list it.
    pub fn admit(&self, kind: &ValueKindName) -> Result<(), TypeProblem> {
        self.0
            .contains(kind)
            .then_some(())
            .ok_or(TypeProblem::NotInList)
    }
}
