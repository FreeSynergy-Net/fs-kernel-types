//! The value of a whole, part by part.
//!
//! Pattern: Composite - a piece is a leaf text or again a whole value. No JSON and no encoded string.

use crate::TypeProblem;
use crate::value_kind::{PartName, Written};

/// Pattern: Composite - one value of a part: a closed set of two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// The text of one basic value (canonical once checked).
    Leaf(Written),
    /// A whole inside the whole.
    Whole(WholeValue),
}

/// Pattern: Value Object - the values of one part, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartValue {
    name: PartName,
    pieces: Vec<Piece>,
}

impl PartValue {
    /// The values of the part `name`.
    #[must_use]
    pub fn new(name: PartName, pieces: Vec<Piece>) -> Self {
        Self { name, pieces }
    }

    /// The part.
    #[must_use]
    pub fn name(&self) -> &PartName {
        &self.name
    }

    /// The values, in order.
    #[must_use]
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }
}

/// Pattern: Composite (node) - the value of a whole; each part at most once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WholeValue {
    parts: Vec<PartValue>,
}

impl WholeValue {
    /// The whole of these parts.
    ///
    /// # Errors
    /// `NotInList`: a part is given twice.
    pub fn new(parts: Vec<PartValue>) -> Result<Self, TypeProblem> {
        let mut seen = std::collections::HashSet::new();
        if !parts.iter().all(|p| seen.insert(p.name.clone())) {
            return Err(TypeProblem::NotInList);
        }
        Ok(Self { parts })
    }

    /// The parts, in the order given.
    #[must_use]
    pub fn parts(&self) -> &[PartValue] {
        &self.parts
    }
}
