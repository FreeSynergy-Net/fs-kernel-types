//! `FieldState`: what one inherited field of an instance holds.
//!
//! Pattern: State – what one inherited field of an instance holds: inherit, own, empty.

/// What one field of an instance holds. For the owner's form only: a reader gets
/// [`Resolved`](super::Resolved) and never sees which state a value came from.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldState<V> {
    /// The value of the template is shown.
    Inherit,
    /// The instance's own value.
    Own(V),
    /// Nothing is shown, whatever the template holds.
    Empty,
}

impl<V: Clone> FieldState<&V> {
    /// The same state with the value owned.
    #[must_use]
    pub fn cloned(&self) -> FieldState<V> {
        match self {
            Self::Inherit => FieldState::Inherit,
            Self::Own(v) => FieldState::Own((*v).clone()),
            Self::Empty => FieldState::Empty,
        }
    }
}
