//! The resolved descriptions of the base kinds above `Object`: `CreativeWork`, `Document`, `Page`.
//!
//! Pattern: Adapter + Singleton – the kits (const data) resolved ONCE, parents first, against `Object` as one registry.

use std::sync::OnceLock;

use super::{KindSheet, PublishedKinds, TypeDescription, TypeRegistry, object_kind};
use crate::kit::{
    CREATIVE_WORK, CREATIVE_WORK_STANDARD, DOCUMENT, DOCUMENT_STANDARD, PAGE_STANDARD,
};
use crate::{CheckedName, KindName};

/// Pattern: Null Object root – the published kinds a base kind may extend: `Object` only.
struct ObjectOnly;

impl PublishedKinds for ObjectOnly {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        (*name == KindName::object()).then(object_kind::object)
    }
}

fn sheet(
    name: &str,
    standard: &str,
    label: &str,
    own: &[crate::FieldDescription],
    parent: KindName,
) -> KindSheet {
    let mut d = TypeDescription::new(name, "fs-types", standard, label);
    d.fields = own.to_vec();
    KindSheet::new(d)
        .expect("the kit description is a valid sheet")
        .extends(parent)
}

/// The resolved kind `name` if it is one of the derived base kinds: `CreativeWork` (fields of [`CREATIVE_WORK`]),
/// `Document` (fields of [`DOCUMENT`]), `Page` (no own field). No commands. Label `creative-work`, `document`, `page`.
pub(super) fn derived(name: &KindName) -> Option<&'static TypeDescription> {
    static ALL: OnceLock<TypeRegistry> = OnceLock::new();
    let reg = ALL.get_or_init(|| {
        let mut reg = TypeRegistry::new();
        let sheets = vec![
            sheet(
                "CreativeWork",
                CREATIVE_WORK_STANDARD,
                "creative-work",
                &CREATIVE_WORK.field_descriptions(),
                KindName::object(),
            ),
            sheet(
                "Document",
                DOCUMENT_STANDARD,
                "document",
                &DOCUMENT.field_descriptions(),
                KindName::creative_work(),
            ),
            sheet("Page", PAGE_STANDARD, "page", &[], KindName::document()),
        ];
        reg.resolve(sheets, &ObjectOnly)
            .expect("the derived base kinds resolve against `Object`");
        reg
    });
    let wanted = [
        KindName::creative_work(),
        KindName::document(),
        KindName::page(),
    ];
    wanted
        .contains(name)
        .then(|| reg.get(name.as_str()))
        .flatten()
}
