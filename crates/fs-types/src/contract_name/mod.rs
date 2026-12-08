//! Names of a contract: text that was checked once, at the edge, and is an object from there on.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - every name of a contract (the kind of an object, later the
//! command key, the kind key, a package name) is a kind of this one thing; only its form differs. Deviation from [`crate::BasicValue`],
//! the nearest base: a `BasicValue` is a field type of `types.capnp` (it has a `BasicType`, it trims what was typed); a name of a
//! contract is no field type and is kept exactly as written. The shape (`parse` -> [`TypeProblem`](crate::TypeProblem)) is the same.

mod checked_name;
mod kind_name;
#[cfg(feature = "conformance")]
mod name_rules;

pub use checked_name::CheckedName;
pub use kind_name::{KIND_NAME_MAX, KindName};
#[cfg(feature = "conformance")]
pub use name_rules::{NameFault, check_name};
