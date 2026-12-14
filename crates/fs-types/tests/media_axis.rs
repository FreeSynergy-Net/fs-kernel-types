//! `Medium` as an axis and the surroundings (VG-2: M18, M19) with the conformance row `SubstitutedForm`.
//!
//! Pattern: Specification (tests of the media axis over the released `Variants` standard).
mod media_support;

use fs_kernel_types::{
    Axis, BasicValue, Chain, CheckedName, CommonSets, Coverage, Depiction, Language, LanguageChain,
    MediaRef, Medium, MediumName, ObjectName, Required, Shown, Surroundings, TypeProblem, Used,
    Variants, WhenMissing,
};

use media_support::*;
#[test]
fn m18_when_missing_is_show_another_by_default_and_show_nothing_for_a_medium() {
    assert_eq!(<Language as Axis>::when_missing(), WhenMissing::ShowAnother);
    assert_eq!(<Medium as Axis>::when_missing(), WhenMissing::ShowNothing);
}

#[test]
fn m18_a_missing_medium_is_never_filled_from_another() {
    let chair = chair();
    for wanted in [&["model-3d"][..], &["sound", "picture-2d"], &["vector-2d"]] {
        let shown = chair.show(&wanting(wanted));
        assert_eq!(shown.value(), None, "{wanted:?}");
        assert_eq!(*shown.used(), Used::Missing);
    }
    assert_eq!(chair.show(&wanting(&[])).value(), None);
}

#[cfg(feature = "conformance")]
mod kit {
    use super::*;
    use fs_kernel_types::kit::variants::{VariantRule, run};

    fn samples() -> Vec<Surroundings> {
        [
            &["picture-2d"][..],
            &["video"],
            &["model-3d"],
            &["sound"],
            &[],
        ]
        .iter()
        .map(|m| wanting(m))
        .collect()
    }

    #[test]
    fn t7_the_depiction_passes_the_released_kit() {
        assert_eq!(run(&chair(), &samples()), vec![]);
        let empty = Depiction::new(name("shop.empty"), vec![]).unwrap();
        assert_eq!(run(&empty, &samples()), vec![]);
    }

    /// A kind that fills a missing medium from another one.
    struct Substitute(ObjectName, MediaRef);

    impl Variants for Substitute {
        type Value = MediaRef;
        type On = Medium;

        fn name(&self) -> &ObjectName {
            &self.0
        }

        fn show(&self, around: &Surroundings) -> Shown<&MediaRef, Medium> {
            match around.media().wanted().first() {
                Some(wanted) if wanted.name().as_str() == "picture-2d" => {
                    Shown::exact(&self.1, wanted.clone())
                }
                Some(wanted) => Shown::fell_back(&self.1, wanted.clone(), medium("picture-2d")),
                None => Shown::missing(),
            }
        }

        fn covers(&self, required: &Required<Medium>) -> Coverage<Medium> {
            Coverage::lacking(
                required
                    .all()
                    .iter()
                    .filter(|m| m.name().as_str() != "picture-2d")
                    .cloned()
                    .collect(),
            )
        }
    }

    #[test]
    fn m18_the_kit_row_substituted_form_goes_red_for_a_kind_that_fills_from_another_medium() {
        let faults = run(&Substitute(name("a.b"), media("a.c")), &samples());
        assert!(
            faults
                .iter()
                .any(|f| f.rule == VariantRule::SubstitutedForm),
            "{faults:?}"
        );
        // and never reports the row "empty for some" for an axis that shows nothing
        assert!(faults.iter().all(|f| f.rule != VariantRule::EmptyForSome));
    }
}

#[test]
fn m19_media_are_a_new_field_of_the_surroundings_and_new_is_unchanged() {
    let plain = Surroundings::new(LanguageChain::new(vec![]), CommonSets::default());
    assert_eq!(plain.media().wanted(), [] as [Medium; 0]);
    assert_eq!(plain.languages().first(), &Language::parse("en").unwrap());
    let picture = plain
        .clone()
        .with_media(Chain::new(vec![medium("picture-2d")]));
    assert_eq!(picture.media().wanted(), [medium("picture-2d")]);
    assert_eq!(picture.languages(), plain.languages());
    assert_eq!(medium("model-3d").wider(), None);
    assert_eq!(<Medium as Axis>::unsaid(), None);
    assert_eq!(Chain::<Medium>::new(vec![]).wanted(), [] as [Medium; 0]);
}

#[test]
fn m19_a_medium_has_a_checked_name() {
    assert_eq!(medium("picture-2d").name().as_str(), "picture-2d");
    for bad in ["Picture", "2d", "a--b", "sound-", "a b"] {
        assert!(Medium::parse(bad).is_err(), "{bad}");
    }
    assert_eq!(MediumName::parse("").unwrap_err(), TypeProblem::Empty);
}
