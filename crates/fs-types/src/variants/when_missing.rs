//! What an axis does when the wanted value is missing.
//!
//! Pattern: Strategy (the answer of an [`Axis`](super::Axis)) – a closed set of two, read in ONE place: the conformance
//! check `kit::variants`.

/// Pattern: Value Object – what a thing may do when the wanted value of an axis is missing. A closed set of two, so a
/// `match` over it is allowed in the one place that reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WhenMissing {
    /// Another value of the axis may be shown, told as a [`Fallback`](super::Fallback) (a language: `fr` missing, `en`
    /// shown). The default of every axis.
    ShowAnother,
    /// Nothing is shown: another value would be something else, not the same thing in another form (a 3D model is never
    /// answered with a picture).
    ShowNothing,
}
