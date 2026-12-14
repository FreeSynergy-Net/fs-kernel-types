//! The media of one thing: the form is an axis, a missing form is missing, never another one.
//!
//! Pattern: Specification (behaviour of `Depiction`, `Medium`, `MediaRef`, `Model`).

use fs_types::{
    Axis, BasicValue, Chain, CheckedName, CommonSets, Coverage, Depiction, LanguageChain, MediaRef,
    MediaType, Medium, MediumName, Model, ObjectName, Reference, Required, Surroundings,
    TypeProblem, Used, Variants, WhenMissing,
};

fn medium(name: &str) -> Medium {
    Medium::new(MediumName::parse(name).unwrap())
}

fn media(name: &str) -> MediaRef {
    MediaRef::new(ObjectName::parse(name).unwrap())
}

fn wanting(names: &[&str]) -> Surroundings {
    Surroundings::new(LanguageChain::new(Vec::new()), CommonSets::default())
        .with_media(Chain::new(names.iter().map(|n| medium(n)).collect()))
}

fn chair() -> Depiction {
    Depiction::new(ObjectName::parse("product.chair").unwrap())
        .with(medium("picture-2d"), media("picture.chair-front"))
        .with(medium("model-3d"), media("model.chair"))
}

#[test]
fn t1_the_gallery_gets_the_picture_and_the_room_the_model() {
    let chair = chair();
    let two = chair.show(&wanting(&["picture-2d"]));
    assert_eq!(two.value().copied(), Some(&media("picture.chair-front")));
    assert_eq!(two.used(), &Used::Exact(medium("picture-2d")));
    let three = chair.show(&wanting(&["model-3d"]));
    assert_eq!(three.value().copied(), Some(&media("model.chair")));
    assert_eq!(three.used(), &Used::Exact(medium("model-3d")));
}

#[test]
fn t2_no_model_means_nothing_never_the_picture() {
    let flat = Depiction::new(ObjectName::parse("product.poster").unwrap())
        .with(medium("picture-2d"), media("picture.poster"));
    // The room wants the model first and would accept the picture second: still nothing.
    for wanted in [&["model-3d"][..], &["model-3d", "picture-2d"]] {
        let shown = flat.show(&wanting(wanted));
        assert_eq!(shown.value(), None, "{wanted:?}");
        assert_eq!(shown.used(), &Used::Missing);
        assert!(shown.fallback().is_none());
    }
}

#[test]
fn a_view_that_wants_nothing_gets_nothing() {
    let around = Surroundings::new(LanguageChain::new(Vec::new()), CommonSets::default());
    assert_eq!(around.media().wanted(), []);
    assert_eq!(chair().show(&around).used(), &Used::Missing);
}

#[test]
fn t3_one_media_object_serves_two_depictions() {
    let a = Depiction::new(ObjectName::parse("product.a").unwrap())
        .with(medium("picture-2d"), media("picture.shared"));
    let b = Depiction::new(ObjectName::parse("product.b").unwrap())
        .with(medium("picture-2d"), media("picture.shared"));
    let around = wanting(&["picture-2d"]);
    assert_eq!(a.show(&around).value(), b.show(&around).value());
}

#[test]
fn t6_a_new_medium_needs_no_code() {
    let sound = medium("sound");
    let d = Depiction::new(ObjectName::parse("product.bell").unwrap())
        .with(sound.clone(), media("sound.bell"));
    assert_eq!(d.show(&wanting(&["sound"])).used(), &Used::Exact(sound));
}

#[test]
fn with_replaces_the_same_medium() {
    let d = chair().with(medium("picture-2d"), media("picture.chair-side"));
    assert_eq!(d.media().count(), 2);
    assert_eq!(
        d.show(&wanting(&["picture-2d"])).value().copied(),
        Some(&media("picture.chair-side"))
    );
}

#[test]
fn covers_names_the_missing_media() {
    let flat = Depiction::new(ObjectName::parse("product.poster").unwrap())
        .with(medium("picture-2d"), media("picture.poster"));
    let need = Required::new(vec![medium("picture-2d"), medium("model-3d")]);
    let cover: Coverage<Medium> = flat.covers(&need);
    assert_eq!(cover.missing(), &[medium("model-3d")]);
    assert!(chair().covers(&need).is_complete());
}

#[test]
fn a_medium_never_widens_and_has_no_default() {
    let m = medium("picture-2d");
    assert_eq!(m.wider(), None);
    assert_eq!(Medium::unsaid(), None);
    assert_eq!(Medium::when_missing(), WhenMissing::ShowNothing);
    assert_eq!(fs_types::Language::when_missing(), WhenMissing::ShowAnother);
}

#[test]
fn medium_names_are_checked() {
    for bad in ["", "Picture", "2d", "picture_2d", "a--b", "a-", "-a", "a b"] {
        assert!(MediumName::parse(bad).is_err(), "{bad}");
    }
    assert_eq!(
        MediumName::parse(&"a".repeat(33)),
        Err(TypeProblem::TooLong)
    );
    assert!(MediumName::parse(&"a".repeat(32)).is_ok());
    assert_eq!(medium("model-3d").to_string(), "model-3d");
}

fn model(media_type: &str) -> Result<Model, TypeProblem> {
    let uri = Reference::parse("https://example.org/chair.glb").unwrap();
    Model::new(uri, MediaType(media_type.to_owned()))
}

#[test]
fn a_model_takes_only_the_two_gltf_types() {
    assert!(model("model/gltf-binary").is_ok());
    assert!(model(" Model/GLTF+JSON ").is_ok());
    assert_eq!(
        model("Model/GLTF+JSON").unwrap().media_type().0,
        "model/gltf+json"
    );
    for bad in [
        "",
        "image/png",
        "model/obj",
        "model/gltf",
        "model/gltf-binary2",
    ] {
        assert_eq!(model(bad), Err(TypeProblem::NotModel), "{bad}");
    }
    assert_eq!(model("model/obj").unwrap_err().code(), "model.not-model");
}
