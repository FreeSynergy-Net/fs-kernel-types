//! [`Shows`] for [`DateTime`].
//!
//! Pattern: Strategy – the instant's kind of [`Shows`]; sorts by the instant, not by the offset it was written in.

use super::{MachineForm, Presentation, Reading, ShowHow, ShowLength, Shows, SortKey};
use crate::{BasicValue, DateTime};

/// Shift so every instant of the years 0000 to 9999 is positive (and the key has a fixed width).
const SHIFT_SECONDS: i64 = 100_000_000_000;

impl Shows for DateTime {
    fn show(&self, how: &ShowHow) -> Presentation {
        let formats = how.formats();
        let text = formats.date_time(self, how.length(), how.language());
        let reading = formats.date_time(self, ShowLength::Long, how.language());
        let at = self.as_chrono();
        let sort = format!(
            "{:013}{:09}",
            at.timestamp().saturating_add(SHIFT_SECONDS),
            at.timestamp_subsec_nanos()
        );
        Presentation::new(text, MachineForm::new(self.canonical()), SortKey::new(sort))
            .with_reading(Reading::new(reading.as_str()))
    }
}
