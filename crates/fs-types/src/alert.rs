//! A reminder (JSCalendar `alerts`), shared by calendar and tasks.
//!
//! Moved down from fs-jscalendar (one definition, §7a.8): fs-jscalendar re-exports it. The alert's `RelativeTo` is [`AlertBase`] here: `location::RelativeTo` also has `Other(String)`, so it is not `Copy`, and `Trigger` is `Copy` (public API of fs-jscalendar).
//!
//! Pattern: Value object — plain data. The shape is field for field the one both topic traits
//! use, so their stand-ins convert without loss.

use crate::Utc;

/// What an offset trigger counts from. RFC 8984 knows only `start` and `end`; for a task `End` means its due time (a task has no
/// end), so tasks use `End` where they say "due". fs-jscalendar re-exports it as `RelativeTo`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AlertBase {
    /// The start.
    Start,
    /// The end (a task: the due time).
    End,
}

/// What a reminder does. RFC 8984 section 4.5.2 also allows IANA-registered and vendor values, so the enum grows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AlertAction {
    /// Show it.
    Display,
    /// Send an e-mail.
    Email,
}

/// When a reminder fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Trigger {
    /// `seconds` from the start or end (negative: before).
    Offset {
        /// Signed distance in seconds.
        seconds: i64,
        /// What it counts from.
        relative_to: AlertBase,
    },
    /// At a fixed instant.
    Absolute {
        /// The instant.
        at: Utc,
    },
}

/// A reminder.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Alert {
    /// Key in the object (JSCalendar `Id`).
    pub key: String,
    /// When it fires.
    pub trigger: Trigger,
    /// What it does.
    pub action: AlertAction,
    /// When it was acknowledged.
    pub acknowledged: Option<Utc>,
}

impl Alert {
    /// Pattern: Factory method - the one way to make the value from outside the crate.
    ///
    /// A reminder that was not acknowledged yet. The struct is `#[non_exhaustive]` (it grows with the standard),
    /// so other crates build it through this function and set `acknowledged` on the value.
    #[must_use]
    pub fn new(key: impl Into<String>, trigger: Trigger, action: AlertAction) -> Self {
        Self {
            key: key.into(),
            trigger,
            action,
            acknowledged: None,
        }
    }
}
