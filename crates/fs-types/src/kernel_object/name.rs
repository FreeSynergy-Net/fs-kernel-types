//! `KernelName`: the reserved namespace word of a kernel object.
//!
//! Pattern: Value Object - checked once, then read as written. Only the kernel publisher may use a name here.

use crate::TypeProblem;
use crate::contract_name::CheckedName;

/// The reserved namespace word: every kernel name starts with `kernel.`.
pub const KERNEL_NAMESPACE: &str = "kernel";

/// The longest kernel name, in bytes (the namespace included).
pub const KERNEL_NAME_MAX: usize = 128;

/// Pattern: Value Object - `kernel.<segment>[.<segment>...]`. A segment is lower-case ASCII letters, digits and `-`, and
/// starts with a letter. No capital letters and no non-ASCII character: a look-alike such as a capital `I` for a small `l`
/// is refused as a character, never compared. Any other namespace is refused. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KernelName {
    name: String,
}

impl CheckedName for KernelName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > KERNEL_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let Some(rest) = text
            .strip_prefix(KERNEL_NAMESPACE)
            .and_then(|r| r.strip_prefix('.'))
        else {
            return Err(TypeProblem::KernelBadName);
        };
        let segment_ok = |s: &str| {
            s.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        };
        if rest.split('.').all(segment_ok) {
            Ok(Self {
                name: text.to_owned(),
            })
        } else {
            Err(TypeProblem::KernelBadName)
        }
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for KernelName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// The reuse check: the two names are the same when they differ at most in ASCII case. Used on raw text from data (a
/// catalog, a signed entry) against a known name, so `Kernel.Roots` cannot shadow `kernel.roots`.
#[must_use]
pub fn same_name_folded(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The prefix reservation, by whole dot-segment: `prefix` reserves `name` when `name` is `prefix` or starts with
/// `prefix` and a dot (`run` reserves `run` and `run.x`, never `runner.x`). Case-folded like [`same_name_folded`]. An
/// empty prefix reserves nothing.
#[must_use]
pub fn reserves(prefix: &str, name: &str) -> bool {
    if prefix.is_empty() || !name.is_char_boundary(prefix.len().min(name.len())) {
        return false;
    }
    let Some(head) = name.get(..prefix.len()) else {
        return false;
    };
    head.eq_ignore_ascii_case(prefix)
        && (name.len() == prefix.len() || name.as_bytes()[prefix.len()] == b'.')
}
