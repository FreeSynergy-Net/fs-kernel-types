//! One thing defined ONCE, all its variants inside (cut text objects, 3.0 and 3.0a): a text and its languages first;
//! icons, sounds and pictures are later kinds.
//!
//! Pattern: Strategy – [`Variants`] is the one interface; every kind is its own object. Told the [`Surroundings`], it
//! answers with one variant and says how it chose ([`Shown`]). Everyone else holds a name ([`ObjectName`], [`Ref`]),
//! never a copy. The shared check of an implementor is `fs_kernel_types::kit::variants` (feature `conformance`).

mod axis;
mod chain;
mod common;
mod coverage;
mod depiction;
mod media_catalog;
mod media_ref;
mod medium;
mod object_name;
mod overrides;
mod shown;
mod standard;
mod surroundings;
mod when_missing;

pub use axis::Axis;
pub use chain::{Chain, LanguageChain};
pub use common::{AlreadyNamed, CommonSet, CommonSets, Lookup, NEAREST_MAX, Ref};
pub use coverage::{Coverage, Reason, Required};
pub use depiction::{Depiction, DuplicateMedium};
pub use media_catalog::{MEDIUM_ENTRIES, MediaCatalog, MediumEntry};
pub use media_ref::MediaRef;
pub use medium::Medium;
pub use object_name::{
    NameProblem, Namespace, OBJECT_NAME_MAX, OBJECT_NAME_SEGMENTS_MAX, ObjectName,
};
pub use overrides::Override;
pub use shown::{Fallback, Shown, Used};
pub use standard::Variants;
pub use surroundings::Surroundings;
pub use when_missing::WhenMissing;
