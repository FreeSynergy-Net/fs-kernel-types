//! The media kits `MediaObject`, `ImageObject`, `AudioObject`, `VideoObject` (contract MB-1, rows K1 to K3).
//!
//! Pattern: Specification (tests of `BaseKinds`, `TypeRegistry::resolve` and the field check over the media kinds).
#![cfg(feature = "ucum")]
mod inherit_support;

use std::collections::BTreeMap;

use fs_kernel_types::kit::{
    AUDIO_OBJECT, IMAGE_OBJECT, MEDIA_KITS, MEDIA_OBJECT, VIDEO_OBJECT, media_dimensions,
};
use fs_kernel_types::{
    BaseKinds, BasicRules, BasicType, BasicValue, CheckedName, KindName, MediaTypeName,
    PublishedKinds, RecordProblem, TypeProblem, UcumTable,
};

use inherit_support::*;

fn record(pairs: &[(&str, &str)]) -> BTreeMap<String, Vec<String>> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), vec![(*v).to_owned()]))
        .collect()
}

fn rules() -> BasicRules {
    BasicRules::standard().with_dimensions(media_dimensions(&UcumTable).unwrap())
}

fn names_of(kind: &KindName) -> Vec<String> {
    let kind = BaseKinds.kind(kind).unwrap();
    kind.fields.iter().map(|x| x.name.clone()).collect()
}

const KINDS: [(&str, &str, &[&str]); 4] = [
    (
        "MediaObject",
        "CreativeWork",
        &["content", "encodingFormat", "contentSize", "uploadDate"],
    ),
    ("ImageObject", "MediaObject", &["width", "height"]),
    ("AudioObject", "MediaObject", &["duration"]),
    (
        "VideoObject",
        "MediaObject",
        &["duration", "width", "height"],
    ),
];

#[test]
fn k1_each_media_kit_lists_the_parent_first_then_its_own_fields_and_no_name_twice() {
    for (name, parent, own) in KINDS {
        let (kind_name, parent_name) = (kind(name), kind(parent));
        let described = BaseKinds.kind(&kind_name).unwrap();
        described.validate().unwrap();
        assert_eq!(
            described.parents(),
            std::slice::from_ref(&parent_name),
            "{name}"
        );
        assert_eq!(described.commands, vec![], "{name}");
        let above = BaseKinds.kind(&parent_name).unwrap();
        assert_eq!(described.fields[..above.fields.len()], above.fields[..]);
        let tail: Vec<&str> = described.fields[above.fields.len()..]
            .iter()
            .map(|x| x.name.as_str())
            .collect();
        assert_eq!(tail, own, "{name}");
        assert!(
            described.fields[above.fields.len()..]
                .iter()
                .all(|x| !x.read_only)
        );
        let all = names_of(&kind_name);
        let mut once = all.clone();
        once.sort();
        once.dedup();
        assert_eq!(once.len(), all.len(), "{name} repeats a field");
        assert_eq!(&all[..3], ["id", "published", "updated"]);
        assert_eq!(
            all[3..8],
            [
                "name",
                "description",
                "datePublished",
                "inLanguage",
                "licence"
            ]
        );
    }
}

#[test]
fn k1_the_own_fields_are_measures_and_durations_not_numbers() {
    let video = BaseKinds.kind(&KindName::video_object()).unwrap();
    let basic = |n: &str| video.fields.iter().find(|x| x.name == n).unwrap().basic;
    assert_eq!(basic("duration"), BasicType::Duration);
    for n in ["width", "height", "contentSize"] {
        assert_eq!(basic(n), BasicType::Measure, "{n}");
    }
    assert_eq!(basic("content"), BasicType::Reference);
    assert_eq!(basic("encodingFormat"), BasicType::MediaType);
    assert_eq!(basic("uploadDate"), BasicType::Date);
    let required: Vec<&str> = video
        .fields
        .iter()
        .filter(|x| x.required)
        .map(|x| x.name.as_str())
        .collect();
    assert_eq!(required, ["id", "content", "encodingFormat"]);
}

#[test]
fn k1_the_media_kit_objects_match_the_kits_and_a_kind_extending_one_resolves() {
    let kits = [&MEDIA_OBJECT, &IMAGE_OBJECT, &AUDIO_OBJECT, &VIDEO_OBJECT];
    for (media, kit) in MEDIA_KITS.iter().zip(kits) {
        assert_eq!(media.kit().name, kit.name);
    }
    assert!(MEDIA_KITS[0].parent().is_none());
    assert!(
        MEDIA_KITS[1..]
            .iter()
            .all(|m| m.parent().unwrap().name == "media_object")
    );
    let r = resolve(vec![sheet(
        "Photograph",
        vec![f("camera")],
        &["ImageObject"],
    )])
    .unwrap();
    let got = names(&r, "Photograph");
    assert_eq!(got.len(), 3 + 5 + 4 + 2 + 1);
    assert_eq!(got[..3], ["id", "published", "updated"]);
    assert_eq!(got.last().unwrap(), "camera");
    let mut once = got.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), got.len());
    assert!(resolve(vec![sheet("Pic", vec![f("width")], &["ImageObject"])]).is_err());
}

#[test]
fn k2_content_size_refuses_a_non_byte_unit_and_width_a_non_pixel_unit() {
    let rules = rules();
    let image = BaseKinds.kind(&KindName::image_object()).unwrap();
    let base = [
        ("content", "https://files.example/a1"),
        ("encodingFormat", "image/png"),
    ];
    let with = |extra: &[(&str, &str)]| {
        let all: Vec<(&str, &str)> = base.iter().chain(extra).copied().collect();
        image.check_record(&rules, &record(&all))
    };
    assert_eq!(
        with(&[
            ("contentSize", "2048 ucum:By"),
            ("width", "640 ucum:{pixel}")
        ]),
        vec![]
    );
    let issues = with(&[("contentSize", "2 ucum:kg")]);
    assert!(
        issues
            .iter()
            .any(|i| i.field == "contentSize" && i.problem == RecordProblem::WrongDimension)
    );
    let issues = with(&[("contentSize", "2 ucum:{pixel}")]);
    assert!(
        issues
            .iter()
            .any(|i| i.field == "contentSize" && i.problem == RecordProblem::WrongDimension)
    );
    for bad in [
        "640 ucum:By",
        "640 ucum:m",
        "640 ucum:{piece}",
        "640 iso4217:EUR",
    ] {
        let issues = with(&[("width", bad), ("height", bad)]);
        for field in ["width", "height"] {
            assert!(
                issues
                    .iter()
                    .any(|i| i.field == field && i.problem == RecordProblem::WrongDimension),
                "{field} {bad}"
            );
        }
    }
}

#[test]
fn k2_without_the_unit_entries_the_measure_fields_are_refused_fail_closed() {
    let video = BaseKinds.kind(&KindName::video_object()).unwrap();
    let rules = BasicRules::standard();
    let r = video.check_record(
        &rules,
        &record(&[
            ("content", "https://files.example/v"),
            ("encodingFormat", "video/webm"),
            ("width", "1920 ucum:{pixel}"),
        ]),
    );
    assert!(
        r.iter()
            .any(|i| i.field == "width" && i.problem == RecordProblem::DimensionUnknown)
    );
}

#[test]
fn k2_the_unit_entries_are_data_with_one_unit_each() {
    let all = media_dimensions(&UcumTable).unwrap();
    let units: Vec<usize> = all.iter().map(|d| d.units().count()).collect();
    assert_eq!(units, [1, 1]);
    let sizes: Vec<&str> = all.iter().map(|d| d.name().as_str()).collect();
    assert_eq!(sizes, ["amount-of-information", "pixel-count"]);
}

#[test]
fn k3_encoding_format_must_fit_the_kit() {
    let ty = |t: &str| MediaTypeName::parse(t).unwrap();
    let [media, image, audio, video] = MEDIA_KITS;
    for t in ["image/png", "image/svg+xml", "image/jxl"] {
        assert_eq!(image.admits(&ty(t)), Ok(()), "{t}");
        assert_eq!(audio.admits(&ty(t)), Err(TypeProblem::BadMediaType), "{t}");
        assert_eq!(video.admits(&ty(t)), Err(TypeProblem::BadMediaType), "{t}");
    }
    for t in ["audio/ogg", "audio/flac"] {
        assert_eq!(audio.admits(&ty(t)), Ok(()));
        assert_eq!(image.admits(&ty(t)), Err(TypeProblem::BadMediaType));
    }
    assert_eq!(video.admits(&ty("video/webm")), Ok(()));
    assert_eq!(
        video.admits(&ty("image/png")),
        Err(TypeProblem::BadMediaType)
    );
    // The base kit takes every family; "imagery/x" is not "image".
    for t in ["image/png", "audio/ogg", "video/mp4", "application/pdf"] {
        assert_eq!(media.admits(&ty(t)), Ok(()));
    }
    assert!(image.admits(&ty("imagery/x")).is_err());
}

#[cfg(feature = "conformance")]
#[test]
fn k1_the_conformance_row_is_green_and_goes_red_for_an_image_object_that_drops_a_field() {
    use fs_kernel_types::kit::inheritance::{InheritRule, run};
    struct Broken(fs_kernel_types::TypeDescription);
    impl PublishedKinds for Broken {
        fn kind(&self, n: &KindName) -> Option<&fs_kernel_types::TypeDescription> {
            if *n == KindName::image_object() {
                Some(&self.0)
            } else {
                BaseKinds.kind(n)
            }
        }
    }
    assert_eq!(run(&BaseKinds), vec![]);
    let mut bad = BaseKinds.kind(&KindName::image_object()).unwrap().clone();
    bad.fields.remove(8);
    assert!(
        run(&Broken(bad))
            .iter()
            .any(|x| x.rule == InheritRule::CreativeWorkBase)
    );
}
