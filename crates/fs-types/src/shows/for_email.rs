//! [`Shows`] for [`EmailAddress`].
//!
//! Pattern: Strategy – the address's kind of [`Shows`]: every reader sees the address as it is (no locale data).

use super::{DisplayText, MachineForm, Presentation, ShowHow, Shows, SortKey};
use crate::{ContactValue, EmailAddress};

impl Shows for EmailAddress {
    fn show(&self, _how: &ShowHow) -> Presentation {
        // The machine form is the addr-spec (a Unicode domain stays Unicode, RFC 6532). It sorts by the ASCII
        // form, the one two equal addresses share.
        Presentation::new(
            DisplayText::new(self.as_str()),
            MachineForm::new(self.as_str()),
            SortKey::new(self.ascii()),
        )
    }
}
