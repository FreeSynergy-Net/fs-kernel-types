//! The conformance check of [`Variants`]: what every kind keeps, run by the test of each one.
//!
//! Pattern: Specification – one check, run by every implementor.

use crate::{Axis, CheckedName, ObjectName, Required, Surroundings, Used, Variants, WhenMissing};

/// Which rule is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VariantRule {
    /// An object that has a value for some viewer answers empty for another one.
    EmptyForSome,
    /// The answer has a value and says it is missing, or the other way round.
    ValueAgainstUsed,
    /// A fallback is told as exact, or an exact answer as a fallback.
    WrongTold,
    /// `covers` and `show` disagree about the most wanted value.
    CoversAgainstShow,
    /// The name does not survive print and parse.
    UnstableName,
    /// The same question gets another answer.
    HiddenState,
    /// An axis that never substitutes another value (`ShowNothing`) answers with a fallback to another value.
    SubstitutedForm,
}

/// Pattern: Value Object – one broken rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct VariantFault {
    /// The rule.
    pub rule: VariantRule,
    /// The place in the samples (0 for a rule about the object itself).
    pub sample: usize,
}

/// Runs the rules over `object`, asked in each of `samples`. Empty answer = green. Samples that want values the
/// object has, lacks and only has a wider form of make the run worth something.
#[must_use]
pub fn run<K: Variants>(object: &K, samples: &[Surroundings]) -> Vec<VariantFault> {
    let mut faults = Vec::new();
    let mut fail = |rule, sample| faults.push(VariantFault { rule, sample });
    let name = object.name();
    if ObjectName::parse(name.as_str()).ok().as_ref() != Some(name)
        || <ObjectName as CheckedName>::as_str(name) != name.to_string()
    {
        fail(VariantRule::UnstableName, 0);
    }
    // The one place that reads `Axis::when_missing`: a `ShowNothing` axis is exempt from `EmptyForSome` (a missing
    // form is missing for that viewer) and is never answered with another value.
    let substitutes = matches!(<K::On as Axis>::when_missing(), WhenMissing::ShowAnother);
    let has_one = samples.iter().any(|s| object.show(s).value().is_some());
    for (at, around) in samples.iter().enumerate() {
        let shown = object.show(around);
        let again = object.show(around);
        if shown.used() != again.used()
            || shown.value().map(|v| std::ptr::from_ref(*v))
                != again.value().map(|v| std::ptr::from_ref(*v))
        {
            fail(VariantRule::HiddenState, at);
        }
        if substitutes && has_one && shown.value().is_none() {
            fail(VariantRule::EmptyForSome, at);
        }
        if !substitutes && shown.fallback().is_some() {
            fail(VariantRule::SubstitutedForm, at);
        }
        if shown.value().is_none() != (*shown.used() == Used::Missing) {
            fail(VariantRule::ValueAgainstUsed, at);
        }
        let chain = <K::On as Axis>::wanted(around);
        let Some(first) = chain.wanted().first() else {
            continue;
        };
        let told_right = match shown.used() {
            Used::Exact(on) => chain.rank(on) == Some(0),
            Used::Fallback(f) => f.wanted() == first && chain.rank(f.used()) != Some(0),
            Used::Untagged | Used::Missing => true,
        };
        if !told_right {
            fail(VariantRule::WrongTold, at);
        }
        let covered = object
            .covers(&Required::new(vec![first.clone()]))
            .is_complete();
        if covered != matches!(shown.used(), Used::Exact(_)) {
            fail(VariantRule::CoversAgainstShow, at);
        }
    }
    faults
}
