//! The trait of a value kind.
//!
//! Pattern: Composite - leaf and whole answer the same questions.

use super::{Canonical, Part, StandardName, ValueKindName, Written};
use crate::TypeProblem;

/// Pattern: Composite - a kind of value. A leaf is one basic type and checks itself through its `Rule`; a whole is a
/// type description whose parts are again value kinds ([`WholeKind`](super::WholeKind)). Tell, don't ask: the kind
/// checks a value. What a kind says about itself was parsed when it was built, so reading it cannot fail.
///
/// Its conformance check: `value_kind::check_value_kind` (feature `conformance`).
pub trait ValueKind: Send + Sync {
    /// The name of the kind.
    fn name(&self) -> &ValueKindName;

    /// The standard it follows: what the kind IS a kind of.
    fn standard(&self) -> &StandardName;

    /// The parts in order; empty for a leaf.
    fn parts(&self) -> &[Part];

    /// Check one written value of a LEAF and give its canonical form.
    ///
    /// # Errors
    /// The first rule the text breaks; a whole answers [`TypeProblem::NotALeaf`] (its parts check themselves).
    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem>;
}
