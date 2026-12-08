//! The conformance check of [`CheckedName`]: what every checked name keeps, run by the test of each one.
//!
//! Pattern: Specification (one check, run by every implementor).

use super::CheckedName;
use crate::TypeProblem;

/// Pattern: Value Object - one broken rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NameFault {
    /// The rule: `good-refused`, `changed`, `bad-accepted`, `wrong-problem`.
    pub rule: &'static str,
    /// The sample that broke it.
    pub about: String,
}

/// Runs the rules of `N` over `good` (accepted and read back unchanged, by `as_str` and `Display`) and `bad` (refused with
/// exactly that problem). The empty text is always asked. Empty answer = green.
#[must_use]
pub fn check_name<N: CheckedName>(good: &[&str], bad: &[(&str, TypeProblem)]) -> Vec<NameFault> {
    let mut faults = Vec::new();
    let mut fail = |rule: &'static str, about: &str| {
        faults.push(NameFault {
            rule,
            about: about.to_owned(),
        });
    };
    for &text in good {
        match N::parse(text) {
            Err(_) => fail("good-refused", text),
            Ok(name) if name.as_str() != text || name.to_string() != text => fail("changed", text),
            Ok(_) => {}
        }
    }
    for &(text, expected) in [("", TypeProblem::Empty)].iter().chain(bad) {
        match N::parse(text) {
            Ok(_) => fail("bad-accepted", text),
            Err(problem) if problem != expected => fail("wrong-problem", text),
            Err(_) => {}
        }
    }
    faults
}
