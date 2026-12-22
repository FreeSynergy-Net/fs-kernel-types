//! The resolved descriptions of the base kinds above `Object`: `CreativeWork`, `Document`, `Page`, `MediaObject`, `ResourceSpecification`,
//! `ImageObject`, `AudioObject`, `VideoObject`, `Collection`, `OrderedCollection`, `List`.
//!
//! Pattern: Adapter + Singleton – the kits (const data) resolved ONCE, parents first, against `Object` as one registry.

use std::sync::OnceLock;

use super::{KindSheet, PublishedKinds, TypeDescription, TypeRegistry, object_kind};
use crate::kit::{
    AUDIO_OBJECT, AUDIO_OBJECT_STANDARD, COLLECTION, COLLECTION_STANDARD, CREATIVE_WORK,
    CREATIVE_WORK_STANDARD, DOCUMENT, DOCUMENT_STANDARD, IMAGE_OBJECT, IMAGE_OBJECT_STANDARD,
    LIST_STANDARD, MEDIA_OBJECT, MEDIA_OBJECT_STANDARD, ORDERED_COLLECTION_STANDARD, PAGE_STANDARD,
    RESOURCE_SPECIFICATION, RESOURCE_SPECIFICATION_STANDARD, VIDEO_OBJECT, VIDEO_OBJECT_STANDARD,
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
/// `Document` (fields of [`DOCUMENT`]), `Page` (no own field), `MediaObject` (extends `CreativeWork`; fields of
/// [`MEDIA_OBJECT`]) and its three kinds `ImageObject`, `AudioObject`, `VideoObject`. No commands. Label `creative-work`, `document`, `page`.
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
            sheet(
                "MediaObject",
                MEDIA_OBJECT_STANDARD,
                "media-object",
                &MEDIA_OBJECT.field_descriptions(),
                KindName::creative_work(),
            ),
            sheet(
                "ImageObject",
                IMAGE_OBJECT_STANDARD,
                "image-object",
                &IMAGE_OBJECT.field_descriptions(),
                KindName::media_object(),
            ),
            sheet(
                "AudioObject",
                AUDIO_OBJECT_STANDARD,
                "audio-object",
                &AUDIO_OBJECT.field_descriptions(),
                KindName::media_object(),
            ),
            sheet(
                "VideoObject",
                VIDEO_OBJECT_STANDARD,
                "video-object",
                &VIDEO_OBJECT.field_descriptions(),
                KindName::media_object(),
            ),
            sheet(
                "Collection",
                COLLECTION_STANDARD,
                "collection",
                &COLLECTION.field_descriptions(),
                KindName::object(),
            ),
            sheet(
                "OrderedCollection",
                ORDERED_COLLECTION_STANDARD,
                "ordered-collection",
                &[],
                KindName::collection(),
            ),
            sheet(
                "List",
                LIST_STANDARD,
                "list",
                &[],
                KindName::ordered_collection(),
            ),
            sheet(
                "ResourceSpecification",
                RESOURCE_SPECIFICATION_STANDARD,
                "resource-specification",
                &RESOURCE_SPECIFICATION.field_descriptions(),
                KindName::object(),
            ),
        ];
        reg.resolve(sheets, &ObjectOnly)
            .expect("the derived base kinds resolve against `Object`");
        reg
    });
    let wanted = [
        KindName::creative_work(),
        KindName::document(),
        KindName::page(),
        KindName::media_object(),
        KindName::image_object(),
        KindName::audio_object(),
        KindName::video_object(),
        KindName::collection(),
        KindName::ordered_collection(),
        KindName::list(),
        KindName::resource_specification(),
    ];
    wanted
        .contains(name)
        .then(|| reg.get(name.as_str()))
        .flatten()
}
