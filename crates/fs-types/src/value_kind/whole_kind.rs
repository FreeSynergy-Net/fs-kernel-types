//! The whole: a type description as a value kind.
//!
//! Pattern: Composite (composite node) - the parts come from the fields: a `reference` with a `target` is a part of the
//! target kind that is `Referred` (without a target: of the kind `reference`, also `Referred`); every other field is
//! `Inline`; `required` and `multiple` give the count. A basic type this version does not know reads as `text`, as
//! [`BasicRules`](crate::BasicRules) does.

use super::{Canonical, Part, StandardName, ValueKind, ValueKindName, Written};
use crate::{TypeDescription, TypeProblem};

impl ValueKind for TypeDescription {
    fn name(&self) -> Result<ValueKindName, TypeProblem> {
        todo!("CV-1 body, after the trait review")
    }

    fn standard(&self) -> Result<StandardName, TypeProblem> {
        todo!("CV-1 body, after the trait review")
    }

    fn parts(&self) -> Result<Vec<Part>, TypeProblem> {
        todo!("CV-1 body, after the trait review")
    }

    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem> {
        todo!("CV-1 body, after the trait review: {written:?}")
    }
}
