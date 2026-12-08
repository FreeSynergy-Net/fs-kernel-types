//! The conformance checks of [`ValueKind`] and [`ValueKinds`], run by the test of each implementor.
//!
//! Pattern: Specification (one check, run by every implementor); a fault is a [`Coded`] code, as everywhere.

use super::{Canonical, ValueKind, ValueKindName, ValueKinds, Written};
use crate::TypeProblem;
use crate::coded::{Coded, ErrorCode};

/// Pattern: Value Object - the broken rule of a value kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueKindCode {
    /// `name`, `standard` or `parts` of the kind failed.
    Undescribed,
    /// Two parts have one name.
    PartTwice,
    /// A good value was refused or got another canonical form.
    GoodRefused,
    /// The canonical form, checked again, changed.
    NotStable,
    /// A bad value was accepted or got another problem.
    BadAccepted,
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
        Self::Undescribed,
        Self::PartTwice,
        Self::GoodRefused,
        Self::NotStable,
        Self::BadAccepted,
        Self::WholeChecked,
        Self::NotFound,
        Self::OtherName,
        Self::UnknownFound,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Undescribed => "undescribed",
            Self::PartTwice => "part-twice",
            Self::GoodRefused => "good-refused",
            Self::NotStable => "not-stable",
            Self::BadAccepted => "bad-accepted",
            Self::WholeChecked => "whole-checked",
            Self::NotFound => "not-found",
            Self::OtherName => "other-name",
            Self::UnknownFound => "unknown-found",
        }
    }
}

/// Runs the rules of one kind: described, part names unique; a leaf over `good` and `bad`; a kind with parts answers
/// `NotALeaf`. Empty answer = green.
#[must_use]
pub fn check_value_kind(
    kind: &dyn ValueKind,
    good: &[(Written, Canonical)],
    bad: &[(Written, TypeProblem)],
) -> Vec<Coded<ValueKindCode>> {
    todo!(
        "CV-1 body, after the trait review: {:?} {good:?} {bad:?}",
        kind.name()
    )
}

/// Runs the rules of a registry: every `known` name is found under its own name, no `unknown` one is. Empty answer =
/// green.
#[must_use]
pub fn check_value_kinds(
    kinds: &dyn ValueKinds,
    known: &[ValueKindName],
    unknown: &[ValueKindName],
) -> Vec<Coded<ValueKindCode>> {
    todo!(
        "CV-1 body, after the trait review: {} {known:?} {unknown:?}",
        known.iter().filter(|n| kinds.find(n).is_some()).count()
    )
}
