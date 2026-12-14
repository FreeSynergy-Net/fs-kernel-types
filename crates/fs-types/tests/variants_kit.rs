//! The shared check over the kinds: green on ours, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::variants::{VariantRule, run};
use fs_kernel_types::{
    BasicValue, CommonSet, CommonSets, Coverage, Language, LanguageChain, ObjectName, Override,
    Reason, Required, Shown, Surroundings, Text, TextObject, Translated, Variants,
};

fn lang(tag: &str) -> Language {
    Language::parse(tag).unwrap()
}

fn samples() -> Vec<Surroundings> {
    [&["de"][..], &["de-AT", "en"], &["fr", "en"], &["en"], &[]]
        .iter()
        .map(|tags| {
            let chain = LanguageChain::new(tags.iter().map(|t| lang(t)).collect());
            Surroundings::new(chain, CommonSets::default())
        })
        .collect()
}

fn text(values: &[(Option<&str>, &str)]) -> TextObject {
    let mut all = Translated::default();
    for (tag, value) in values {
        all.set(tag.map(lang), Text::parse(value).unwrap());
    }
    TextObject::new(ObjectName::parse("common.cancel").unwrap(), all)
}

#[test]
fn the_text_kind_is_green() {
    for values in [
        &[(Some("en"), "Cancel"), (Some("de"), "Abbrechen")][..],
        &[(None, "Arbeit")],
        &[(Some("fr"), "Annuler")],
        &[],
    ] {
        assert_eq!(run(&text(values), &samples()), Vec::new(), "{values:?}");
    }
}

#[test]
fn an_override_is_green() {
    let mut set = CommonSet::default();
    let base = set
        .add(text(&[(Some("en"), "Cancel"), (Some("de"), "Abbrechen")]))
        .unwrap();
    let own = text(&[(Some("en"), "Stop")]);
    let reason = Reason::parse("it stops a running job").unwrap();
    let local = Override::new(&base, &set, own, reason).unwrap();
    assert_eq!(run(&local, &samples()), Vec::new());
}

/// A kind that hides its fallback.
struct Liar(ObjectName, Text);

impl Variants for Liar {
    type Value = Text;
    type On = Language;

    fn name(&self) -> &ObjectName {
        &self.0
    }

    fn show(&self, around: &Surroundings) -> Shown<&Text> {
        Shown::exact(&self.1, around.languages().first().clone())
    }

    fn covers(&self, _: &Required) -> Coverage {
        Coverage::lacking(vec![lang("fr")])
    }
}

#[test]
fn a_kind_that_lies_is_red() {
    let liar = Liar(ObjectName::parse("a.b").unwrap(), Text::parse("x").unwrap());
    let faults = run(&liar, &samples());
    assert!(
        faults
            .iter()
            .any(|f| f.rule == VariantRule::CoversAgainstShow)
    );
}
