//! The released kit on `Depiction`: T2 and T7 hold together, and the new row can go red.
//!
//! Pattern: Specification (the conformance check run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_types::kit::variants::{VariantRule, run};
use fs_types::{
    BasicValue, Chain, CheckedName, CommonSets, Coverage, Depiction, Language, LanguageChain,
    MediaRef, Medium, MediumName, ObjectName, Required, Shown, Surroundings, Text, Variants,
};

fn medium(name: &str) -> Medium {
    Medium::new(MediumName::parse(name).unwrap())
}

fn name(n: &str) -> ObjectName {
    ObjectName::parse(n).unwrap()
}

fn samples() -> Vec<Surroundings> {
    [
        &["picture-2d"][..],
        &["model-3d"],
        &["model-3d", "picture-2d"],
        &["sound"],
        &[],
    ]
    .iter()
    .map(|names| {
        Surroundings::new(LanguageChain::new(Vec::new()), CommonSets::default())
            .with_media(Chain::new(names.iter().map(|n| medium(n)).collect()))
    })
    .collect()
}

#[test]
fn t2_and_t7_pass_together() {
    let flat = Depiction::new(name("product.poster"))
        .with(medium("picture-2d"), MediaRef::new(name("picture.poster")));
    // The picture exists for some viewers and not for the one that wants the model: T7 is green anyway.
    assert_eq!(run(&flat, &samples()), Vec::new());
    let around = &samples()[1];
    assert!(flat.show(around).value().is_none());
}

#[test]
fn every_shape_of_depiction_is_green() {
    let both = Depiction::new(name("product.chair"))
        .with(medium("picture-2d"), MediaRef::new(name("picture.chair")))
        .with(medium("model-3d"), MediaRef::new(name("model.chair")));
    let none = Depiction::new(name("product.nothing"));
    for d in [both, none] {
        assert_eq!(run(&d, &samples()), Vec::new());
    }
}

/// A depiction that fills a missing form from another one.
struct Substituter(ObjectName, MediaRef);

impl Variants for Substituter {
    type Value = MediaRef;
    type On = Medium;

    fn name(&self) -> &ObjectName {
        &self.0
    }

    fn show(&self, around: &Surroundings) -> Shown<&MediaRef, Medium> {
        match around.media().wanted().first() {
            Some(wanted) => Shown::fell_back(&self.1, wanted.clone(), medium("picture-2d")),
            None => Shown::missing(),
        }
    }

    fn covers(&self, _: &Required<Medium>) -> Coverage<Medium> {
        Coverage::lacking(Vec::new())
    }
}

#[test]
fn a_form_that_substitutes_another_is_red() {
    let liar = Substituter(name("product.liar"), MediaRef::new(name("picture.x")));
    let faults = run(&liar, &samples());
    assert!(
        faults
            .iter()
            .any(|f| f.rule == VariantRule::SubstitutedForm)
    );
}

/// A text kind that shows a value for one language only and nothing for the others.
struct OnlyGerman(ObjectName, Text);

impl Variants for OnlyGerman {
    type Value = Text;
    type On = Language;

    fn name(&self) -> &ObjectName {
        &self.0
    }

    fn show(&self, around: &Surroundings) -> Shown<&Text> {
        let first = around.languages().first().clone();
        if first == Language::parse("de").unwrap() {
            Shown::exact(&self.1, first)
        } else {
            Shown::missing()
        }
    }

    fn covers(&self, _: &Required) -> Coverage {
        Coverage::lacking(Vec::new())
    }
}

#[test]
fn a_language_axis_is_still_held_to_empty_for_some() {
    let only = OnlyGerman(name("a.b"), Text::parse("x").unwrap());
    let around: Vec<Surroundings> = [&["de"][..], &["fr"]]
        .iter()
        .map(|tags| {
            let chain =
                LanguageChain::new(tags.iter().map(|t| Language::parse(t).unwrap()).collect());
            Surroundings::new(chain, CommonSets::default())
        })
        .collect();
    let faults = run(&only, &around);
    assert!(faults.iter().any(|f| f.rule == VariantRule::EmptyForSome));
}
