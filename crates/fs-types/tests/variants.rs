//! `variants` and the text kind: names, the lookup, what is told, the shared sets, the override.

use fs_kernel_types::{
    BasicValue, CheckedName, CommonSet, CommonSets, Language, LanguageChain, Lookup, NameProblem,
    ObjectName, Override, Reason, Ref, Required, Surroundings, Text, TextObject, Translated,
    TypeProblem, Used, Variants,
};

fn lang(tag: &str) -> Language {
    Language::parse(tag).unwrap()
}

fn chain(tags: &[&str]) -> LanguageChain {
    LanguageChain::new(tags.iter().map(|t| lang(t)).collect())
}

fn name(text: &str) -> ObjectName {
    ObjectName::parse(text).unwrap()
}

fn text(called: &str, values: &[(&str, &str)]) -> TextObject {
    let mut all = Translated::default();
    for (tag, value) in values {
        let tag = (!tag.is_empty()).then(|| lang(tag));
        all.set(tag, Text::parse(value).unwrap());
    }
    TextObject::new(name(called), all)
}

fn word(shown: &fs_kernel_types::Shown<&Text>) -> Option<String> {
    shown.value().map(|v| v.canonical())
}

fn around(tags: &[&str]) -> Surroundings {
    Surroundings::new(chain(tags), CommonSets::default())
}

#[test]
fn a_name_has_one_spelling() {
    assert_eq!(name("common.new").namespace().as_str(), "common");
    assert!(ObjectName::parse("sound.x-freesynergy-done").is_ok());
    for (written, problem) in [
        ("", NameProblem::Empty),
        ("common", NameProblem::NoNamespace),
        ("a.b.c.d.e.f.g.h.i", NameProblem::TooManySegments),
        ("common..new", NameProblem::EmptySegment),
        ("common.", NameProblem::EmptySegment),
        ("common.-new", NameProblem::Hyphen),
        ("common.new--one", NameProblem::Hyphen),
        ("menu_new.a", NameProblem::Character),
        ("Common.new", NameProblem::Character),
    ] {
        assert_eq!(ObjectName::parse(written), Err(problem), "{written:?}");
    }
    let long = format!("a.{}", "b".repeat(95));
    assert_eq!(ObjectName::parse(&long), Err(NameProblem::TooLong));
    assert_eq!(
        <ObjectName as CheckedName>::parse("common"),
        Err(TypeProblem::Character)
    );
}

#[test]
fn the_chain_widens_and_is_never_empty() {
    assert_eq!(LanguageChain::new(Vec::new()).first(), &lang("en"));
    assert_eq!(chain(&["de", "de", "en"]).wanted().len(), 2);
    let has = [lang("zh"), lang("zh-Hant")];
    assert_eq!(
        chain(&["zh-Hant-TW-x-own"]).look_up(has.iter()),
        Some(&has[1])
    );
    assert_eq!(chain(&["fr"]).look_up(has.iter()), None);
}

#[test]
fn a_text_says_what_it_chose() {
    let cancel = text("common.cancel", &[("en", "Cancel"), ("de", "Abbrechen")]);
    let exact = cancel.values().show(&chain(&["de-AT", "en"]));
    assert_eq!(word(&exact).as_deref(), Some("Abbrechen"));
    assert_eq!(*exact.used(), Used::Exact(lang("de")));

    let fell = cancel.values().show(&chain(&["fr", "en"]));
    assert_eq!(word(&fell).as_deref(), Some("Cancel"));
    let fallback = fell.fallback().unwrap();
    assert_eq!(
        (fallback.wanted(), fallback.used()),
        (&lang("fr"), &lang("en"))
    );

    let own = text("tasks.own.name", &[("", "Arbeit")]);
    assert_eq!(*own.values().show(&chain(&["de"])).used(), Used::Untagged);

    let only = text("a.b", &[("fr", "Annuler")]);
    assert!(only.values().show(&chain(&["de"])).fallback().is_some());

    let none = text("a.b", &[]);
    assert_eq!(*none.values().show(&chain(&["de"])).used(), Used::Missing);

    let lacking = cancel.values().covers(&[lang("de-CH"), lang("fr")]);
    assert_eq!(lacking.missing(), [lang("fr")]);
}

#[test]
#[allow(deprecated)]
fn pick_still_answers_as_before() {
    let t = text("a.b", &[("", "plain"), ("pt", "pt"), ("en", "en")]);
    let picked = |tags: &[Language]| t.values().pick(tags).map(BasicValue::canonical);
    assert_eq!(picked(&[]).as_deref(), Some("plain"));
    assert_eq!(picked(&[lang("pt-BR")]).as_deref(), Some("pt"));
    assert_eq!(picked(&[lang("de")]).as_deref(), Some("plain"));
}

#[test]
fn a_shared_text_is_referred_to_and_overridden_with_a_reason() {
    let mut set = CommonSet::default();
    let new = set
        .add(text("common.new", &[("en", "New"), ("de", "Neu")]))
        .unwrap();
    assert!(set.add(text("common.new", &[])).is_err());

    let host = Surroundings::new(chain(&["de"]), CommonSets::default().with(set));
    assert_eq!(word(&new.find(&host).show(&host)).as_deref(), Some("Neu"));

    let wrong: Ref<TextObject> = Ref::new(name("common.nwe"));
    let lookup = wrong.find(&host);
    assert_eq!(*lookup.show(&host).used(), Used::Missing);
    let Lookup::Unknown { nearest, .. } = lookup else {
        panic!("unknown name was found");
    };
    assert_eq!(nearest, [name("common.new")]);

    let set = host.common().of::<TextObject>().unwrap();
    let own = text("tasks.new", &[("en", "New task")]);
    let reason = Reason::parse("names the thing it makes").unwrap();
    let local = Override::new(&new, set, own, reason).unwrap();
    assert_eq!(local.base(), new);
    // The own language wins; a language it does not have comes from the shared text.
    assert_eq!(word(&local.show(&host)).as_deref(), Some("Neu"));
    let english = around(&["en"]);
    assert_eq!(word(&local.show(&english)).as_deref(), Some("New task"));
    let french = around(&["fr", "en"]);
    assert_eq!(word(&local.show(&french)).as_deref(), Some("New task"));
    let wanted = Required::new(vec![lang("de"), lang("fr")]);
    assert_eq!(local.covers(&wanted).missing(), [lang("fr")]);
    assert!(Reason::parse("  ").is_err());
}
