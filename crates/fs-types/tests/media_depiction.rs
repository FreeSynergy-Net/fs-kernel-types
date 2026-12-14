//! `Depiction`, `MediaRef`, `Model` (VG-2: M20, M21) and the contract rows K4 to K6.
//!
//! Pattern: Specification (tests of the media kinds over the released `Variants` standard).
mod media_support;

use fs_kernel_types::{
    BasicValue, Chain, CheckedName, CommonSet, CommonSets, Depiction, KindName, LanguageChain,
    MediaCatalog, MediaRef, MediaTypeName, MediumEntry, Model, Ref, Reference, Required,
    Surroundings, TypeProblem, Used, Variants,
};

use media_support::*;

#[test]
fn m20_a_depiction_holds_one_media_ref_per_medium_and_refuses_a_duplicate() {
    let twice = Depiction::new(
        name("shop.chair"),
        vec![
            (medium("video"), media("a.b")),
            (medium("video"), media("a.c")),
        ],
    );
    assert_eq!(twice.unwrap_err().0, medium("video"));
    assert_eq!(chair().media().count(), 2);
}

#[test]
fn m20_a_media_ref_is_the_name_of_one_media_object_and_a_work_holds_no_bytes() {
    let a = chair();
    let b = Depiction::new(
        name("shop.chair-copy"),
        vec![(medium("picture-2d"), media("shop.chair-poster"))],
    )
    .unwrap();
    let from_a = a.show(&wanting(&["picture-2d"])).into_value().unwrap();
    let from_b = b.show(&wanting(&["picture-2d"])).into_value().unwrap();
    assert_eq!(from_a, from_b, "T3: one media object, two references");
    assert_eq!(from_a.name().as_str(), "shop.chair-poster");
}

#[test]
fn m21_a_model_is_only_a_gltf_type() {
    let uri = || Reference::parse("https://files.example/chair.glb").unwrap();
    for ok in ["model/gltf-binary", "model/gltf+json", "Model/GLTF-Binary"] {
        let model = Model::parse(uri(), ok).unwrap();
        assert_eq!(model.uri(), &uri());
        assert!(model.media_type().as_str().starts_with("model/gltf"));
    }
    for bad in [
        "image/png",
        "model/obj",
        "model/gltf",
        "application/octet-stream",
        "model/gltf-binary+x",
    ] {
        assert_eq!(
            Model::parse(uri(), bad).unwrap_err(),
            TypeProblem::BadMediaType,
            "{bad}"
        );
    }
    assert!(Model::parse(uri(), "not a type").is_err());
    assert!(Model::new(uri(), MediaTypeName::parse("model/gltf+json").unwrap()).is_ok());
}

#[test]
fn k4_one_work_gives_the_gallery_the_poster_and_the_player_the_video() {
    let chair = chair();
    let gallery = chair.show(&wanting(&["picture-2d"]));
    let player = chair.show(&wanting(&["video"]));
    assert_eq!(
        gallery.value().unwrap().name().as_str(),
        "shop.chair-poster"
    );
    assert_eq!(player.value().unwrap().name().as_str(), "shop.chair-clip");
    assert_eq!(*gallery.used(), Used::Exact(medium("picture-2d")));
    assert_eq!(*player.used(), Used::Exact(medium("video")));
    assert!(
        chair
            .covers(&Required::new(vec![medium("video")]))
            .is_complete()
    );
    assert_eq!(
        chair
            .covers(&Required::new(vec![medium("model-3d"), medium("video")]))
            .missing(),
        [medium("model-3d")]
    );
}

#[test]
fn k5_two_owners_with_the_same_bytes_have_two_media_objects_and_see_nothing_of_each_other() {
    // The same bytes, two owners: two names (the namespace is the owner), so two media objects.
    let (mine, yours) = (media("ann.poster"), media("ben.poster"));
    assert_ne!(mine, yours);
    let make = |owner: &str, media_name: &MediaRef| {
        let depiction = Depiction::new(
            name(&format!("{owner}.chair")),
            vec![(medium("picture-2d"), media_name.clone())],
        )
        .unwrap();
        let mut set = CommonSet::default();
        let reference = set.add(depiction).unwrap();
        let around = Surroundings::new(LanguageChain::new(vec![]), CommonSets::default().with(set))
            .with_media(Chain::new(vec![medium("picture-2d")]));
        (reference, around)
    };
    let (ann_ref, ann) = make("ann", &mine);
    let (ben_ref, ben) = make("ben", &yours);
    let seen = |r: &Ref<Depiction>, around: &Surroundings| {
        r.find(around)
            .show(around)
            .value()
            .map(|m| m.name().to_string())
    };
    assert_eq!(seen(&ann_ref, &ann).as_deref(), Some("ann.poster"));
    assert_eq!(seen(&ben_ref, &ben).as_deref(), Some("ben.poster"));
    assert_eq!(seen(&ben_ref, &ann), None, "ann never sees ben's depiction");
    assert_eq!(seen(&ann_ref, &ben), None, "ben never sees ann's depiction");
}

#[test]
fn k6_a_new_medium_from_data_shows_in_a_view_with_no_code_change() {
    // `hologram` exists in no code: it is an entry of data (a name and the kit it resolves to).
    let catalog = MediaCatalog::standard();
    assert_eq!(catalog.kit_of(&medium("hologram")), None);
    let catalog = catalog.with(MediumEntry::parse("hologram", "VideoObject").unwrap());
    assert_eq!(
        catalog.kit_of(&medium("hologram")),
        Some(&KindName::video_object())
    );
    let depiction = Depiction::new(
        name("shop.lamp"),
        vec![(medium("hologram"), media("shop.lamp-holo"))],
    )
    .unwrap();
    let shown = depiction.show(&wanting(&["hologram"]));
    assert_eq!(shown.value().unwrap().name().as_str(), "shop.lamp-holo");
    assert_eq!(depiction.show(&wanting(&["picture-2d"])).value(), None);
}

#[test]
fn the_default_entries_name_the_media_kit_each_medium_resolves_to() {
    let catalog = MediaCatalog::standard();
    let kit = |m: &str| catalog.kit_of(&medium(m)).map(|k| k.as_str().to_owned());
    assert_eq!(kit("picture-2d").as_deref(), Some("ImageObject"));
    assert_eq!(kit("vector-2d").as_deref(), Some("ImageObject"));
    assert_eq!(kit("sound").as_deref(), Some("AudioObject"));
    assert_eq!(kit("video").as_deref(), Some("VideoObject"));
    assert_eq!(kit("model-3d").as_deref(), Some("Model"));
    for (m, k) in fs_kernel_types::MEDIUM_ENTRIES {
        assert!(MediumEntry::parse(m, k).is_ok());
    }
}
