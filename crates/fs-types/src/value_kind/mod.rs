//! Value kinds: the basic types and the type descriptions behind ONE trait, with a name object.
//!
//! Pattern: Composite - a value kind is a leaf ([`BasicKind`], one [`BasicType`](crate::BasicType) checked by its
//! [`Rule`](crate::Rule)) or a whole of named [`Part`]s ([`WholeKind`], from a [`TypeDescription`](crate::TypeDescription)). No second type
//! system: this module adds the trait and the name, the checks stay where they are.

mod basic_kind;
mod basic_words;
mod choices;
mod count;
mod kind;
mod kinds;
mod name;
mod part;
#[cfg(feature = "conformance")]
mod rules;
mod standard;
mod value_text;
mod whole_kind;

pub use basic_kind::BasicKind;
pub use choices::Choices;
pub use count::Count;
pub use kind::ValueKind;
pub use kinds::ValueKinds;
pub use name::{VALUE_KIND_NAME_MAX, ValueKindName};
pub use part::{Held, PART_NAME_MAX, Part, PartName};
#[cfg(feature = "conformance")]
pub use rules::{ValueKindCode, check_value_kind, check_value_kinds};
pub use standard::{STANDARD_NAME_MAX, StandardName};
pub use value_text::{Canonical, Written};
pub use whole_kind::WholeKind;
