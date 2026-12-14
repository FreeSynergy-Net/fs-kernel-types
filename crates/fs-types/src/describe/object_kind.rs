//! The description of the base kind `Object`, made once from the kit.
//!
//! Pattern: Adapter + Singleton – `kit::OBJECT` (const data) as the one resolved `TypeDescription` of the base kind.

use std::sync::OnceLock;

use super::TypeDescription;
use crate::kit::{OBJECT, OBJECT_STANDARD};

/// The base kind: no parents, no commands, the fields of [`OBJECT`] (read-only), label `object`.
pub(super) fn object() -> &'static TypeDescription {
    static BASE: OnceLock<TypeDescription> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut d = TypeDescription::new("Object", "fs-types", OBJECT_STANDARD, "object");
        d.fields = OBJECT.field_descriptions();
        d
    })
}
