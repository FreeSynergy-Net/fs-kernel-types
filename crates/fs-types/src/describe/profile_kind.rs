//! The description of the base kind `Profile`, made once from the base kind `Object`.
//!
//! Pattern: Prototype root (data) – the base kind every profile sort extends (`PersonProfile`, `PermitProfile`,
//! `SettingsProfile`, `<Program>Profile`); its descendants take ONE parent, said by data (its lineage marker), not by a
//! name test. The kind has no field and no command of its own: it hands out no template id and no owner (those are
//! private to the store of the sort, never a field of a profile kind). The sorts are published by their owner modules.

use std::sync::OnceLock;

use super::{TypeDescription, object_kind};
use crate::KindName;
use crate::types_capnp::Lineage;

/// The standard the base kind follows. The wire type of a sort is the sort's own business.
const PROFILE_STANDARD: &str = "ActivityStreams 2 Object";

/// The base kind: extends `Object` only, has exactly the fields of `Object` (read-only), no commands, label `profile`,
/// and the lineage marker `Single`.
pub(super) fn profile() -> &'static TypeDescription {
    static BASE: OnceLock<TypeDescription> = OnceLock::new();
    BASE.get_or_init(|| {
        let object = object_kind::object();
        let mut d = TypeDescription::new("Profile", "fs-types", PROFILE_STANDARD, "profile");
        d.fields.clone_from(&object.fields);
        d.extends = vec![KindName::object()];
        d.lineage = Lineage::Single;
        d
    })
}
