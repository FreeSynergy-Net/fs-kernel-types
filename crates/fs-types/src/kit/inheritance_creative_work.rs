//! Row K9 of the resolution check: the base kind `CreativeWork`.
//!
//! Pattern: Specification – what `CreativeWork` must be wherever it is published; a published set without it is green.

use crate::{KindName, PublishedKinds};

/// K9: `CreativeWork` (if published) passes `validate`, extends exactly `Object` (which must be published too), has no
/// commands, lists the fields of `Object` first and unchanged, and every field of its own is editable.
pub(super) fn creative_work_base(published: &dyn PublishedKinds) -> bool {
    let Some(base) = published.kind(&KindName::creative_work()) else {
        return true;
    };
    let Some(object) = published.kind(&KindName::object()) else {
        return false;
    };
    let n = object.fields.len();
    base.validate().is_ok()
        && base.parents() == [KindName::object()]
        && base.commands.is_empty()
        && base.fields.len() > n
        && base.fields[..n] == object.fields[..]
        && base.fields[n..].iter().all(|f| !f.read_only)
}
