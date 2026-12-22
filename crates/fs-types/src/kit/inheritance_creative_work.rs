//! Row K9 of the resolution check: the derived base kinds `CreativeWork`, `Document`, `Page` the media kinds and the collection kinds.
//!
//! Pattern: Specification – what each derived base kind must be wherever it is published; a kind not published is green.

use crate::{KindName, PublishedKinds};

/// K9: each of `CreativeWork` (parent `Object`), `Document` (parent `CreativeWork`), `Page` (parent `Document`), if
/// published, passes `validate`, extends exactly that parent (published too), has no commands, lists the parent's
/// fields first and unchanged, and every field of its own is editable.
pub(super) fn creative_work_base(published: &dyn PublishedKinds) -> bool {
    [
        (KindName::creative_work(), KindName::object()),
        (KindName::document(), KindName::creative_work()),
        (KindName::page(), KindName::document()),
        (KindName::media_object(), KindName::creative_work()),
        (KindName::image_object(), KindName::media_object()),
        (KindName::audio_object(), KindName::media_object()),
        (KindName::video_object(), KindName::media_object()),
        (KindName::collection(), KindName::object()),
        (KindName::ordered_collection(), KindName::collection()),
        (KindName::list(), KindName::ordered_collection()),
        (KindName::resource_specification(), KindName::object()),
    ]
    .iter()
    .all(|(kind, parent)| extends_cleanly(published, kind, parent))
}

fn extends_cleanly(published: &dyn PublishedKinds, kind: &KindName, parent: &KindName) -> bool {
    let Some(base) = published.kind(kind) else {
        return true;
    };
    let Some(above) = published.kind(parent) else {
        return false;
    };
    let n = above.fields.len();
    base.validate().is_ok()
        && base.parents() == [parent.clone()]
        && base.commands.is_empty()
        && base.fields.len() >= n
        && base.fields[..n] == above.fields[..]
        && base.fields[n..].iter().all(|f| !f.read_only)
}
