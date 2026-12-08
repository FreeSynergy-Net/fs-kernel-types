//! `Translated`: one value in every language it exists in (AS2 `nameMap`, `summaryMap`, `contentMap`).
//!
//! Pattern: Value Object – the languages are inside; told the reader's chain, it answers itself and says what it chose.
//! Moved here from `fs-kernel-catalogs`, which re-exports it. No text type of its own: the values are [`Text`] and
//! [`MultilineText`], the key is a [`Language`] (BCP 47).

use crate::{Coverage, Language, LanguageChain, MultilineText, Shown, Text};

/// A value by language; the entry without a language is the untagged one (AS2 plain `name`). All languages are
/// carried; which one a person reads is their setting, asked here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translated<V>(Vec<(Option<Language>, V)>);

/// One line in every language (a title, a summary, a caption).
pub type Line = Translated<Text>;
/// A longer text in every language (a description, release notes).
pub type Prose = Translated<MultilineText>;

impl<V> Default for Translated<V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<V> Translated<V> {
    /// A value that exists only untranslated.
    #[must_use]
    pub fn plain(value: V) -> Self {
        Self(vec![(None, value)])
    }

    /// Sets the value of one language (`None` = untagged); a second value for the same language replaces the first.
    pub fn set(&mut self, language: Option<Language>, value: V) {
        match self.0.iter_mut().find(|(l, _)| *l == language) {
            Some(slot) => slot.1 = value,
            None => self.0.push((language, value)),
        }
    }

    /// The value without a language, when there is one.
    #[must_use]
    pub fn untagged(&self) -> Option<&V> {
        self.0.iter().find(|(l, _)| l.is_none()).map(|(_, v)| v)
    }

    fn tags(&self) -> impl Iterator<Item = &Language> + Clone {
        self.0.iter().filter_map(|(l, _)| l.as_ref())
    }

    fn of(&self, language: &Language) -> Option<&V> {
        self.0
            .iter()
            .find(|(l, _)| l.as_ref() == Some(language))
            .map(|(_, v)| v)
    }

    /// The text answers for the reader: a language of the chain (RFC 4647 Lookup), else the untagged value, else the
    /// first language it has, else missing; and it says which of these it is.
    #[must_use]
    pub fn show(&self, chain: &LanguageChain) -> Shown<&V> {
        let wanted = chain.first();
        if let Some((used, value)) = chain
            .look_up(self.tags())
            .and_then(|l| Some((l, self.of(l)?)))
        {
            return if chain.rank(used) == Some(0) {
                Shown::exact(value, used.clone())
            } else {
                Shown::fell_back(value, wanted.clone(), used.clone())
            };
        }
        if let Some(value) = self.untagged() {
            return Shown::untagged(value);
        }
        match self.0.iter().find_map(|(l, v)| Some((l.as_ref()?, v))) {
            Some((used, value)) => Shown::fell_back(value, wanted.clone(), used.clone()),
            None => Shown::missing(),
        }
    }

    /// Which of these languages are missing. A wider form counts (`de` serves `de-AT`), the untagged value does not.
    #[must_use]
    pub fn covers(&self, required: &[Language]) -> Coverage {
        Coverage::lacking(
            required
                .iter()
                .filter(|r| {
                    LanguageChain::new(vec![(*r).clone()])
                        .look_up(self.tags())
                        .is_none()
                })
                .cloned()
                .collect(),
        )
    }

    /// The value for a person, without saying which language it is: the first of `wanted` that exists (RFC 4647
    /// Lookup), then the untagged one.
    #[deprecated = "use show; pick hides which language it chose (untagged() for the untagged value)"]
    #[must_use]
    pub fn pick(&self, wanted: &[Language]) -> Option<&V> {
        let found = (!wanted.is_empty())
            .then(|| LanguageChain::new(wanted.to_vec()))
            .and_then(|chain| chain.look_up(self.tags()));
        found.and_then(|l| self.of(l)).or_else(|| self.untagged())
    }

    /// The languages it exists in, in the order they were set (`None` = untagged).
    pub fn languages(&self) -> impl Iterator<Item = Option<&Language>> {
        self.0.iter().map(|(l, _)| l.as_ref())
    }

    /// True when there is no value in any language.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
