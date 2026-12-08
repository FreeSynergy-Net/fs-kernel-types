//! The trait of a value kind.
//!
//! Pattern: Composite - leaf and whole answer the same questions.

use super::{Canonical, Part, StandardName, ValueKindName, Written};
use crate::TypeProblem;

/// Pattern: Composite - a kind of value. A leaf is one basic type and checks itself through its `Rule`; a whole is a
/// type description whose parts are again value kinds. Tell, don't ask: the kind checks a value.
///
/// `name`, `standard` and `parts` can fail because the fields of a `TypeDescription` are plain text until fs-types 0.2;
/// for a leaf and for a description a `TypeRegistry` admitted with a standard they do not.
///
/// Its conformance check: `value_kind::check_value_kind` (feature `conformance`).
pub trait ValueKind: Send + Sync {
    /// The name of the kind.
    ///
    /// # Errors
    /// The text is no [`ValueKindName`].
    fn name(&self) -> Result<ValueKindName, TypeProblem>;

    /// The standard it follows: what the kind IS a kind of.
    ///
    /// # Errors
    /// No standard is written, or the text is no [`StandardName`].
    fn standard(&self) -> Result<StandardName, TypeProblem>;

    /// The parts in order; empty for a leaf.
    ///
    /// # Errors
    /// A part has a name or a target that is no name.
    fn parts(&self) -> Result<Vec<Part>, TypeProblem>;

    /// Check one written value of a LEAF and give its canonical form.
    ///
    /// # Errors
    /// The first rule the text breaks; a whole answers [`TypeProblem::NotALeaf`] (its parts check themselves).
    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem>;
}
