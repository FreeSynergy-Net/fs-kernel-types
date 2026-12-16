//! [`Shows`] for [`LocalDateTime`].
//!
//! Pattern: Strategy – the wall-clock date-time's kind of [`Shows`].

use super::{MachineForm, Presentation, Reading, ShowHow, ShowLength, Shows, SortKey};
use crate::LocalDateTime;

impl Shows for LocalDateTime {
    fn show(&self, how: &ShowHow) -> Presentation {
        let formats = how.formats();
        let text = formats.local_date_time(self, how.length(), how.language());
        let reading = formats.local_date_time(self, ShowLength::Long, how.language());
        let canonical = LocalDateTime::canonical(self);
        // Years 0000 to 9999, fixed width: the text sorts like the value.
        Presentation::new(
            text,
            MachineForm::new(canonical.as_str()),
            SortKey::new(canonical),
        )
        .with_reading(Reading::new(reading.as_str()))
    }
}
