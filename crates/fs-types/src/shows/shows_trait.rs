//! [`Shows`]: the standard every value that a reader sees is a kind of.
//!
//! Pattern: Strategy – one interface, one object per value kind.

use super::{Presentation, ShowHow, ShowLength};

/// Pattern: Strategy – a value tells a reader how it looks. Tell, don't ask: the caller hands over the reader
/// ([`ShowHow`]) and gets the typed answer ([`Presentation`]); it never formats the value itself and never reads the
/// canonical text for the screen.
pub trait Shows {
    /// The value for this reader: display text, machine form, sort key, accessible reading.
    fn show(&self, how: &ShowHow) -> Presentation;

    /// The short form, whatever length `how` says.
    fn show_short(&self, how: &ShowHow) -> Presentation {
        self.show(&how.with_length(ShowLength::Short))
    }

    /// The long form, whatever length `how` says.
    fn show_long(&self, how: &ShowHow) -> Presentation {
        self.show(&how.with_length(ShowLength::Long))
    }
}
