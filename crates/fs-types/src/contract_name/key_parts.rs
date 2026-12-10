//! The one rule of the parts of a dotted key.
//!
//! Pattern: Specification - what a part of a kind key, a command word or a command key looks like; the three names
//! ask this one place instead of each holding a copy.

/// Whether `text` is one or more parts joined by `.`: every part at least one byte of lower-case ASCII letters, digits,
/// `-` or `_`. No empty part (`note.`, `note..doc`, `.note`).
pub(super) fn all_parts_plain(text: &str) -> bool {
    let inside = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_');
    text.split('.')
        .all(|part| !part.is_empty() && part.bytes().all(inside))
}
