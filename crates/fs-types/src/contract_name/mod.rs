//! Names of a contract: text that was checked once, at the edge, and is an object from there on.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - every name of a contract (the kind of an object, the key of a
//! kind, the key and the word of a command, a provider, later a package name) is a kind of this one thing; only its form differs. Deviation from [`crate::BasicValue`],
//! the nearest base: a `BasicValue` is a field type of `types.capnp` (it has a `BasicType`, it trims what was typed); a name of a
//! contract is no field type and is kept exactly as written. The shape (`parse` -> [`TypeProblem`](crate::TypeProblem)) is the same.

mod checked_name;
mod command_key;
mod command_word;
mod dimension_name;
mod key_parts;
mod kind_key;
mod kind_name;
mod mark_name;
mod medium_name;
#[cfg(feature = "conformance")]
mod name_rules;
mod provider_name;
mod sample_source;
mod workflow_name;

pub use checked_name::CheckedName;
pub use command_key::{COMMAND_KEY_MAX, CommandKey};
pub use command_word::{COMMAND_WORD_MAX, CommandWord};
pub use dimension_name::{DIMENSION_NAME_MAX, DimensionName};
pub use kind_key::{KIND_KEY_MAX, KindKey};
pub use kind_name::{KIND_NAME_MAX, KindName};
pub use mark_name::{MARK_NAME_MAX, MarkName};
pub use medium_name::{MEDIUM_NAME_MAX, MediumName};
#[cfg(feature = "conformance")]
pub use name_rules::{NameFault, check_name};
pub use provider_name::{PROVIDER_NAME_MAX, ProviderName};
pub use sample_source::{SAMPLE_SOURCE_MAX, SampleSource};
pub use workflow_name::{WORKFLOW_NAME_MAX, WorkflowName};
