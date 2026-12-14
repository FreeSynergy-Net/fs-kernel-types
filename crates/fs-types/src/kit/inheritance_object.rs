//! Row K8 of the resolution check: the base kind `Object`.
//!
//! Pattern: Specification – what `Object` must be wherever it is published; a published set without it is green.

use crate::{
    BasicType, FieldDescription, KindName, KindSheet, PublishedKinds, TypeDescription, TypeRegistry,
};

/// K8: `Object` (if published) passes `validate`, has no parents and no commands, only read-only fields, `id` first and
/// required; a kind that extends it lists them first and read-only, then its own.
pub(super) fn object_base(published: &dyn PublishedKinds) -> bool {
    let Some(base) = published.kind(&KindName::object()) else {
        return true;
    };
    let plain = base.validate().is_ok()
        && base.parents().is_empty()
        && base.commands.is_empty()
        && !base.fields.is_empty()
        && base.fields.iter().all(|f| f.read_only);
    plain && base.fields[0].required && child_lists_them_first(base, published)
}

fn child_lists_them_first(base: &TypeDescription, published: &dyn PublishedKinds) -> bool {
    let own = FieldDescription::new("kitOwn", BasicType::Text).label("kit.own");
    let d = TypeDescription::new("KitChild", "fs-kit", "Kit", "kit.child").field(own);
    let Ok(sheet) = KindSheet::new(d) else {
        return false;
    };
    let mut reg = TypeRegistry::new();
    if reg
        .resolve(vec![sheet.extends(KindName::object())], published)
        .is_err()
    {
        return false;
    }
    let Some(child) = reg.get("KitChild") else {
        return false;
    };
    let names: Vec<&str> = child.fields.iter().map(|f| f.name.as_str()).collect();
    let base_names: Vec<&str> = base.fields.iter().map(|f| f.name.as_str()).collect();
    names.len() == base_names.len() + 1
        && names[..base_names.len()] == base_names[..]
        && child.fields[..base.fields.len()]
            .iter()
            .all(|f| f.read_only)
        && child.commands.is_empty()
        && child.parents() == [KindName::object()]
        && !child.fields.last().is_none_or(|f| f.read_only)
}
