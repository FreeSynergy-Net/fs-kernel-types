//! The leaf: a basic type as a value kind.
//!
//! Pattern: Adapter - [`BasicType`] and its [`Rule`](crate::Rule) behind [`ValueKind`]; no check is written twice.

use super::{Canonical, Part, StandardName, ValueKind, ValueKindName, Written};
use crate::TypeProblem;
use crate::types_capnp::BasicType;

/// Pattern: Composite (leaf) - the value kind of one basic type. There is none for [`BasicType::Unknown`].
#[derive(Debug)]
pub struct BasicKind {
    basic: BasicType,
}

impl BasicKind {
    /// The one leaf of `kind`; `None` for [`BasicType::Unknown`].
    #[must_use]
    pub fn of(kind: BasicType) -> Option<&'static Self> {
        todo!("CV-1 body, after the trait review: {kind:?}")
    }
}

impl ValueKind for BasicKind {
    fn name(&self) -> Result<ValueKindName, TypeProblem> {
        todo!("CV-1 body, after the trait review: {:?}", self.basic)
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
