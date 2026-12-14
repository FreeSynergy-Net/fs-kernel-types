//! [`WhenMissing`]: what an axis does when the wanted value is not there.
//!
//! Pattern: Strategy (data of an [`Axis`](super::Axis)) – a closed set of TWO, read in ONE place: the conformance kit
//! (`kit::variants::run`), which skips the row "empty for some" for an axis that shows nothing and adds the row
//! "substituted form". A language may fall back to another language; a medium never turns into another medium.

/// What an axis answers when the wanted value is missing. A closed set of two, matched in one place (the kit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum WhenMissing {
    /// Another value may be shown instead, and the answer says so (`Used::Fallback`). The default of every axis.
    #[default]
    ShowAnother,
    /// Nothing is shown (`Used::Missing`): a 3D room that wants a model never gets a picture instead.
    ShowNothing,
}
