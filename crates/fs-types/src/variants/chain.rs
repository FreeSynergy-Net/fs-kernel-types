//! [`Chain`]: what a viewer wants on one axis.
//!
//! Pattern: Value Object – the wanted values, most wanted first, with the lookup inside.

use super::Axis;
use crate::Language;

/// Pattern: Value Object – the values a viewer wants on ONE axis, most wanted first, no value twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain<A: Axis>(Vec<A>);

/// The languages a reader wants, most wanted first. Built once by the host from the language setting.
pub type LanguageChain = Chain<Language>;

impl<A: Axis> Chain<A> {
    /// The chain of `wanted`, in that order, each value once. An empty list gives the axis' [`Axis::unsaid`] value.
    #[must_use]
    pub fn new(wanted: Vec<A>) -> Self {
        let mut once: Vec<A> = Vec::with_capacity(wanted.len());
        for value in wanted {
            if !once.contains(&value) {
                once.push(value);
            }
        }
        if once.is_empty() {
            once.extend(A::unsaid());
        }
        Self(once)
    }

    /// The wanted values, most wanted first.
    #[must_use]
    pub fn wanted(&self) -> &[A] {
        &self.0
    }

    /// The lookup over the values a thing HAS: the first wanted value, or a wider form of it, that is among them.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // the caller hands over its iterator (the signature of the cut)
    pub fn look_up<'a>(&self, has: impl Iterator<Item = &'a A> + Clone) -> Option<&'a A> {
        for wanted in &self.0 {
            let mut asked = Some(wanted.clone());
            while let Some(value) = asked {
                if let Some(found) = has.clone().find(|h| **h == value) {
                    return Some(found);
                }
                asked = value.wider();
            }
        }
        None
    }

    /// The place of the first wanted value that reaches `value` (itself or by widening); `None` when none does.
    #[must_use]
    pub fn rank(&self, value: &A) -> Option<usize> {
        self.0.iter().position(|wanted| {
            std::iter::successors(Some(wanted.clone()), A::wider).any(|a| a == *value)
        })
    }
}

impl Chain<Language> {
    /// The most wanted language.
    #[must_use]
    pub fn first(&self) -> &Language {
        // Never empty: `new` puts `Axis::unsaid` into an empty chain, and there is no other constructor.
        &self.0[0]
    }
}
