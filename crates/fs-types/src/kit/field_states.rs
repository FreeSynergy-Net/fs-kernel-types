//! The conformance check of [`TemplateRule`] over [`FieldStates`]: what every sort keeps, run by the test of each one.
//!
//! Pattern: Specification – one check, run by every sort's rule.

use crate::{FieldState, FieldStates, PartName, Resolved, Sensitivity, TemplateRule};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

/// Which row is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldRule {
    /// F1: Inherit resolves to the template's value.
    InheritShowsTemplate,
    /// F2: an own value wins over the template's.
    OwnWins,
    /// F3: Empty hides the template's value.
    EmptyHides,
    /// F4: a field the instance never heard of (a late field) resolves Empty.
    LateFieldEmpty,
    /// F5: after leaving the template the ordinary fields hold what they showed, as own values; a sensitive one is Empty unless kept.
    DetachKeepsShown,
    /// F6: a refused write leaves the state unchanged.
    RefusedChangesNothing,
    /// F7: the same question gets the same answer.
    NotDeterministic,
    /// F8: Inherit with no template, or of a field the template holds no value for, is refused.
    EmptyInheritRefused,
    /// F9: an own value that no longer fits resolves Empty and is reported.
    UnfitHidden,
    /// F10: a value the rule refuses is refused on `set`.
    RefusedOnWrite,
    /// F11: a sensitive field does not start as Inherit when a template is adopted.
    SensitiveStartsEmpty,
}

/// Pattern: Value Object – one broken row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldFault {
    /// The row.
    pub rule: FieldRule,
}

/// What the check needs to know about one sort.
#[derive(Clone, Debug)]
pub struct FieldSample<V> {
    /// An ordinary field (the rule says `Open`).
    pub plain: PartName,
    /// The template's value for it.
    pub template_value: V,
    /// An own value the rule admits for it, different from the template's.
    pub own_value: V,
    /// A value the rule refuses for it; `None` when the sort refuses nothing.
    pub refused: Option<V>,
    /// A field the rule says is sensitive, with the template's value; `None` when the sort has none.
    pub sensitive: Option<(PartName, V)>,
    /// A field name nobody told the instance about and the template lacks.
    pub unknown: PartName,
}

/// Runs the rows over `rule`. Empty answer = green.
#[must_use]
pub fn run<V, R>(rule: &R, sample: &FieldSample<V>) -> Vec<FieldFault>
where
    V: Clone + PartialEq + Debug,
    R: TemplateRule<V>,
{
    let mut faults = Vec::new();
    let mut fail = |rule| faults.push(FieldFault { rule });
    let p = &sample.plain;
    let mut values = BTreeMap::from([(p.clone(), sample.template_value.clone())]);
    if let Some((n, v)) = &sample.sensitive {
        values.insert(n.clone(), v.clone());
    }
    let template = Resolved::new(values);
    let shown =
        |s: &FieldStates<V>, f: &PartName| s.resolve(Some(&template), rule).value(f).cloned();
    let mut inherit = FieldStates::<V>::without_template();
    let set =
        |s: &mut FieldStates<V>, f: &PartName, to| s.set(f.clone(), to, Some(&template), rule);
    let _ = set(&mut inherit, p, FieldState::Inherit);
    if shown(&inherit, p).as_ref() != Some(&sample.template_value) {
        fail(FieldRule::InheritShowsTemplate);
    }
    if shown(&inherit, p) != shown(&inherit, p) {
        fail(FieldRule::NotDeterministic);
    }
    let mut own = inherit.clone();
    let _ = set(&mut own, p, FieldState::Own(sample.own_value.clone()));
    if shown(&own, p).as_ref() != Some(&sample.own_value) {
        fail(FieldRule::OwnWins);
    }
    let mut empty = inherit.clone();
    let _ = set(&mut empty, p, FieldState::Empty);
    if shown(&empty, p).is_some() {
        fail(FieldRule::EmptyHides);
    }
    if shown(&inherit, &sample.unknown).is_some()
        || inherit.state(&sample.unknown) != FieldState::Empty
    {
        fail(FieldRule::LateFieldEmpty);
    }
    let mut gone = inherit.clone();
    if let Some((n, _)) = &sample.sensitive {
        let _ = set(&mut gone, n, FieldState::Inherit);
    }
    let after = gone.detached(&template, rule, &BTreeSet::new());
    let kept = sample.sensitive.as_ref().map(|(n, _)| {
        gone.detached(&template, rule, &BTreeSet::from([n.clone()]))
            .state(n)
            .cloned()
    });
    let sensitive_ok = sample.sensitive.as_ref().is_none_or(|(n, v)| {
        rule.sensitivity(n) == Sensitivity::Sensitive
            && after.state(n) == FieldState::Empty
            && kept == Some(FieldState::Own(v.clone()))
    });
    if after.state(p) != FieldState::Own(&sample.template_value) || !sensitive_ok {
        fail(FieldRule::DetachKeepsShown);
    }
    if let Some(bad) = &sample.refused {
        let before = own.clone();
        let mut tried = own;
        let refused = set(&mut tried, p, FieldState::Own(bad.clone())).is_err();
        if !refused {
            fail(FieldRule::RefusedOnWrite);
        }
        if tried != before {
            fail(FieldRule::RefusedChangesNothing);
        }
        let stored =
            FieldStates::restore(BTreeMap::from([(p.clone(), bad.clone())]), BTreeSet::new());
        let hidden = stored.as_ref().is_ok_and(|s| {
            shown(s, p).is_none() && s.unfit(Some(&template), rule).iter().any(|(n, _)| n == p)
        });
        if !hidden {
            fail(FieldRule::UnfitHidden);
        }
    }
    let mut none = FieldStates::<V>::without_template();
    let no_template = none
        .set(p.clone(), FieldState::Inherit, None, rule)
        .is_err();
    let absent = none
        .set(
            sample.unknown.clone(),
            FieldState::Inherit,
            Some(&template),
            rule,
        )
        .is_err();
    if !no_template || !absent {
        fail(FieldRule::EmptyInheritRefused);
    }
    if let Some((n, _)) = &sample.sensitive {
        let adopted = FieldStates::adopting(std::slice::from_ref(n), rule);
        if adopted.state(n) != FieldState::Empty {
            fail(FieldRule::SensitiveStartsEmpty);
        }
    }
    faults
}
