//! The conformance checks of [`ValueKind`] and [`ValueKinds`], run by the test of each implementor.
//!
//! Pattern: Specification (one check, run by every implementor); a fault is a [`Coded`] code, as everywhere.

use std::collections::BTreeSet;

use super::{ValueKind, ValueKindName, ValueKinds, Written};
use crate::coded::{Coded, ErrorCode};
use crate::types_capnp::BasicType;
use crate::{CheckedName, TypeProblem};

/// Pattern: Value Object - the broken rule of a value kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueKindCode {
    /// A leaf with parts.
    LeafWithParts,
    /// Two parts have one name.
    PartTwice,
    /// A good value was refused or got another canonical form.
    GoodRefused,
    /// The canonical form, checked again, changed.
    NotStable,
    /// A bad value was accepted or got another problem.
    BadAccepted,
    /// The leaf `choice`, which has no list, did not answer `NotInList`.
    ListlessChoice,
    /// A whole did not answer `NotALeaf`.
    WholeChecked,
    /// A known name was not found.
    NotFound,
    /// The kind found has another name than the one asked for.
    OtherName,
    /// An unknown name was found.
    UnknownFound,
}

impl ErrorCode for ValueKindCode {
    const PREFIX: &'static str = "value-kind-fault-";
    const ALL: &'static [Self] = &[
        Self::LeafWithParts,
        Self::PartTwice,
        Self::GoodRefused,
        Self::NotStable,
        Self::BadAccepted,
        Self::ListlessChoice,
        Self::WholeChecked,
        Self::NotFound,
        Self::OtherName,
        Self::UnknownFound,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::LeafWithParts => "leaf-with-parts",
            Self::PartTwice => "part-twice",
            Self::GoodRefused => "good-refused",
            Self::NotStable => "not-stable",
            Self::BadAccepted => "bad-accepted",
            Self::ListlessChoice => "listless-choice",
            Self::WholeChecked => "whole-checked",
            Self::NotFound => "not-found",
            Self::OtherName => "other-name",
            Self::UnknownFound => "unknown-found",
        }
    }
}

fn fault(code: ValueKindCode, about: &str) -> Coded<ValueKindCode> {
    Coded::new(code).with_text("about", about)
}

/// Runs the rules of one kind. Part names are unique. A leaf has no parts, gives for every `good` value the canonical
/// text written beside it (stable when checked again) and refuses every `bad` one with that problem; the leaf `choice`
/// answers `NotInList`. A whole answers `NotALeaf` to every value given. Empty answer = green.
#[must_use]
pub fn check_value_kind(
    kind: &dyn ValueKind,
    good: &[(Written, Written)],
    bad: &[(Written, TypeProblem)],
) -> Vec<Coded<ValueKindCode>> {
    let mut faults = Vec::new();
    let name = kind.name().as_str();
    let mut seen = BTreeSet::new();
    for part in kind.parts() {
        if !seen.insert(part.name()) {
            faults.push(fault(ValueKindCode::PartTwice, part.name().as_str()));
        }
    }
    let Some(basic) = kind.name().as_basic() else {
        let probe = Written::new("x");
        let given = good
            .iter()
            .map(|(w, _)| w)
            .chain(bad.iter().map(|(w, _)| w));
        for written in std::iter::once(&probe).chain(given) {
            if kind.check(written) != Err(TypeProblem::NotALeaf) {
                faults.push(fault(ValueKindCode::WholeChecked, written.as_str()));
            }
        }
        return faults;
    };
    if !kind.parts().is_empty() {
        faults.push(fault(ValueKindCode::LeafWithParts, name));
    }
    if basic == BasicType::Choice && kind.check(&Written::new("x")) != Err(TypeProblem::NotInList) {
        faults.push(fault(ValueKindCode::ListlessChoice, name));
    }
    for (written, expected) in good {
        match kind.check(written) {
            Ok(canonical) if canonical.as_str() == expected.as_str() => {
                if kind.check(expected).ok() != Some(canonical) {
                    faults.push(fault(ValueKindCode::NotStable, written.as_str()));
                }
            }
            _ => faults.push(fault(ValueKindCode::GoodRefused, written.as_str())),
        }
    }
    for (written, problem) in bad {
        if kind.check(written) != Err(*problem) {
            faults.push(fault(ValueKindCode::BadAccepted, written.as_str()));
        }
    }
    faults
}

/// Runs the rules of a registry: the leaf of every [`BasicType::ALL`] and every `known` name is found under its own
/// name, no `unknown` one is. Empty answer = green.
#[must_use]
pub fn check_value_kinds(
    kinds: &dyn ValueKinds,
    known: &[ValueKindName],
    unknown: &[ValueKindName],
) -> Vec<Coded<ValueKindCode>> {
    let mut faults = Vec::new();
    let leaves: Vec<ValueKindName> = BasicType::ALL
        .iter()
        .filter_map(|&basic| ValueKindName::basic(basic))
        .collect();
    for name in leaves.iter().chain(known) {
        match kinds.find(name) {
            None => faults.push(fault(ValueKindCode::NotFound, name.as_str())),
            Some(found) if found.name() != name => {
                faults.push(fault(ValueKindCode::OtherName, name.as_str()));
            }
            Some(_) => {}
        }
    }
    for name in unknown {
        if kinds.find(name).is_some() {
            faults.push(fault(ValueKindCode::UnknownFound, name.as_str()));
        }
    }
    faults
}
