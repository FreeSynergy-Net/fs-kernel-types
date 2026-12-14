//! `Difference`: whether an operand is a point on a scale or a difference between two points.
//!
//! Pattern: Value Object - a closed two-way answer with a name, so no bare `bool` crosses the interface.

/// Whether the second operand of a sum is a point (20 Cel) or a difference between two points (5 K as a step).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Difference {
    /// A point on the scale: two points cannot be added on an affine scale.
    Point,
    /// A difference between two points: it moves a point.
    Delta,
}
