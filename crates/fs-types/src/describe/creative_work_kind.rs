//! The description of the base kind `CreativeWork`, made once from the kit on top of `Object`.
//!
//! Pattern: Adapter + Singleton – `kit::CREATIVE_WORK` (const data) resolved against `Object` as the one resolved
//! `TypeDescription` of the base kind.

use std::sync::OnceLock;

use super::{KindSheet, PublishedKinds, TypeDescription, TypeRegistry, object_kind};
use crate::KindName;
use crate::kit::{CREATIVE_WORK, CREATIVE_WORK_STANDARD};

/// Pattern: Null Object root – the published kinds a base kind may extend: `Object` only.
struct ObjectOnly;

impl PublishedKinds for ObjectOnly {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        (*name == KindName::object()).then(object_kind::object)
    }
}

/// The base kind: extends `Object`, so `id`, `published`, `updated` (read-only) first, then the fields of
/// [`CREATIVE_WORK`]; no commands, label `creative-work`.
pub(super) fn creative_work() -> &'static TypeDescription {
    static BASE: OnceLock<TypeDescription> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut own = TypeDescription::new(
            "CreativeWork",
            "fs-types",
            CREATIVE_WORK_STANDARD,
            "creative-work",
        );
        own.fields = CREATIVE_WORK.field_descriptions();
        let sheet = KindSheet::new(own)
            .expect("the kit description is a valid sheet")
            .extends(KindName::object());
        let mut reg = TypeRegistry::new();
        reg.resolve(vec![sheet], &ObjectOnly)
            .expect("`CreativeWork` resolves against `Object`");
        reg.get("CreativeWork").expect("just resolved").clone()
    })
}
