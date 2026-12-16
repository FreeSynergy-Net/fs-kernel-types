//! [`Shows`] for [`PhoneNumber`].
//!
//! Pattern: Strategy – the number's kind of [`Shows`]: grouped as its country writes it, the same for every reader
//! (the grouping belongs to the number, not to the reader's locale, so no [`super::Formats`] method).

use super::{MachineForm, Presentation, ShowHow, Shows, SortKey};
use crate::{ContactValue, PhoneNumber};

impl Shows for PhoneNumber {
    fn show(&self, _how: &ShowHow) -> Presentation {
        // E.164 is the stored and exchanged form, and it sorts like the number's plain text.
        Presentation::new(
            self.grouped(),
            MachineForm::new(self.as_str()),
            SortKey::new(self.as_str()),
        )
    }
}
