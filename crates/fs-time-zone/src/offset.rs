//! `UtcOffset`: how far a zone is ahead of UTC at one instant.
//!
//! Pattern: Value Object - one meaning (an offset), no bare number handed out.

/// An offset from UTC in whole seconds, east positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcOffset(i32);

impl UtcOffset {
    /// From seconds east of UTC.
    #[must_use]
    pub fn from_seconds(seconds: i32) -> Self {
        Self(seconds)
    }

    /// Seconds east of UTC.
    #[must_use]
    pub fn seconds(&self) -> i32 {
        self.0
    }
}
