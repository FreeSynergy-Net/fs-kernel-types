//! [`Shows`] for [`Time`].
//!
//! Pattern: Strategy – the time of day's kind of [`Shows`].

use super::{MachineForm, Presentation, Reading, ShowHow, ShowLength, Shows, SortKey};
use crate::{BasicValue, Time};

impl Shows for Time {
    fn show(&self, how: &ShowHow) -> Presentation {
        let formats = how.formats();
        let text = formats.time(self, how.length(), how.language());
        let reading = formats.time(self, ShowLength::Long, how.language());
        // Fixed width, nanoseconds in full: ".5" and ".25" would sort wrong as text.
        let sort = format!(
            "{:02}{:02}{:02}{:09}",
            self.hour(),
            self.minute(),
            self.second(),
            self.nanosecond()
        );
        Presentation::new(text, MachineForm::new(self.canonical()), SortKey::new(sort))
            .with_reading(Reading::new(reading.as_str()))
    }
}
