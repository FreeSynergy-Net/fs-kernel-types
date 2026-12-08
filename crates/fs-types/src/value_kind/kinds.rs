//! Every value kind by its name.
//!
//! Pattern: Registry - the existing [`TypeRegistry`] answers for the wholes, [`BasicKind`] for the leaves; there is no
//! second registry.

use super::{BasicKind, ValueKind, ValueKindName};
use crate::{CheckedName, TypeRegistry};

/// Pattern: Registry - every value kind by its name: the leaves of the basic types and the wholes the type descriptions
/// declare. A name it does not know answers `None`, never a crash.
///
/// Its conformance check: `value_kind::check_value_kinds` (feature `conformance`).
pub trait ValueKinds: Send + Sync {
    /// The kind called `name`.
    fn find(&self, name: &ValueKindName) -> Option<&dyn ValueKind>;
}

impl ValueKinds for TypeRegistry {
    fn find(&self, name: &ValueKindName) -> Option<&dyn ValueKind> {
        match name.as_basic() {
            Some(basic) => BasicKind::of(basic).map(|leaf| leaf as &dyn ValueKind),
            None => self
                .whole(name.as_str())
                .map(|whole| whole as &dyn ValueKind),
        }
    }
}
