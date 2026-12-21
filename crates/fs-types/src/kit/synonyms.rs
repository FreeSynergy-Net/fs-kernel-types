//! The conformance check of a [`Synonyms`] catalog: what every catalog keeps, run by the test of each reader's catalog.
//!
//! Pattern: Specification - one check, run against every catalog (the shipped one and any a program builds).

use crate::{CheckedName, Synonymous, Synonyms};

/// Which rule is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SynonymRule {
    /// A short form does not resolve to its full name.
    ShortNotResolved,
    /// A full name was taken for a short form of something else.
    FullTreatedAsShort,
    /// Normalising a short form does not give the full name (the stored form), or normalising twice changes it.
    NotNormalised,
    /// A short form written in other case (upper, lower, first letter capital) does not give the full name.
    CaseSensitive,
}

/// Pattern: Value Object - the broken rules of one table.
pub fn run<N: Synonymous>(catalog: &Synonyms) -> Vec<SynonymRule> {
    let mut broken = Vec::new();
    for (short, full) in catalog.entries::<N>() {
        if catalog
            .canonical::<N>(short)
            .map(|n| n.as_str().to_owned())
            .as_deref()
            != Some(full)
        {
            broken.push(SynonymRule::ShortNotResolved);
        }
        if catalog.canonical::<N>(full).is_some() {
            broken.push(SynonymRule::FullTreatedAsShort);
        }
        let up = short.to_uppercase();
        let cap: String = short
            .chars()
            .enumerate()
            .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
            .collect();
        for spelled in [up, cap] {
            if catalog
                .normalise::<N>(&spelled)
                .ok()
                .as_ref()
                .map(CheckedName::as_str)
                != Some(full)
            {
                broken.push(SynonymRule::CaseSensitive);
            }
        }
        let once = catalog.normalise::<N>(short);
        let twice = once
            .as_ref()
            .ok()
            .and_then(|n| catalog.normalise::<N>(n.as_str()).ok());
        if once.as_ref().ok().map(CheckedName::as_str) != Some(full) || once.ok() != twice {
            broken.push(SynonymRule::NotNormalised);
        }
    }
    broken
}
