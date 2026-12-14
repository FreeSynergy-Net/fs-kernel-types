//! The one rule of a lower-case kebab word, and of a dotted row of them.
//!
//! Pattern: Specification - what a part of a cost name looks like; the two checked names ask this one place.

use crate::TypeProblem;

/// The longest cost name, in bytes.
pub(super) const NAME_MAX: usize = 64;

/// Checks `text`: 1 to [`NAME_MAX`] bytes; the first a lower-case ASCII letter; the rest lower-case ASCII letters, digits and
/// `-`; no part empty, no part starting or ending with `-`, no `--`. Parts are joined by `.` only when `dotted`.
pub(super) fn check(text: &str, dotted: bool) -> Result<(), TypeProblem> {
    let Some(first) = text.bytes().next() else {
        return Err(TypeProblem::Empty);
    };
    if text.len() > NAME_MAX {
        return Err(TypeProblem::TooLong);
    }
    let inside = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    let plain = |part: &str| {
        !part.is_empty()
            && part.bytes().all(inside)
            && !part.starts_with('-')
            && !part.ends_with('-')
            && !part.contains("--")
    };
    let parts_ok = if dotted {
        text.split('.').all(plain)
    } else {
        plain(text)
    };
    if first.is_ascii_lowercase() && parts_ok {
        Ok(())
    } else {
        Err(TypeProblem::Character)
    }
}
