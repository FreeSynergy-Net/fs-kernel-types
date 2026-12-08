//! [`Variants`]: the standard every shared thing with variants is a kind of.
//!
//! Pattern: Strategy – one interface, one object per kind.

use super::{Axis, Coverage, ObjectName, Required, Shown, Surroundings};

/// Pattern: Strategy – one thing defined ONCE, all its variants inside; told the surroundings, it answers with one
/// variant and says how it chose.
pub trait Variants: Send + Sync {
    /// What one variant is (a text value, an icon file, a sound file, a picture rendition).
    type Value;
    /// What its variants differ on (a text: the language).
    type On: Axis;

    /// The stable name all users refer to (`common.cancel`).
    fn name(&self) -> &ObjectName;

    /// Tell, don't ask: picks the variant for these surroundings and says which one it is.
    fn show(&self, around: &Surroundings) -> Shown<&Self::Value, Self::On>;

    /// Does it carry what a release requires? The object answers; nobody checks afterwards.
    fn covers(&self, required: &Required<Self::On>) -> Coverage<Self::On>;
}
