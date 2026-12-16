//! [`Shows`] for [`Date`].
//!
//! Pattern: Strategy – the date's kind of [`Shows`]: the ISO text is the stored form and sorts like the date.

use super::{DisplayText, MachineForm, Presentation, Reading, ShowHow, ShowLength, Shows, SortKey};
use crate::{BasicValue, Date};

impl Shows for Date {
    fn show(&self, how: &ShowHow) -> Presentation {
        let canonical = self.canonical();
        let formats = how.formats();
        let text: DisplayText = formats.date(self, how.length(), how.language());
        let reading = formats.date(self, ShowLength::Long, how.language());
        // Years 0000 to 9999, four digits: the ISO text sorts like the date.
        Presentation::new(
            text,
            MachineForm::new(canonical.as_str()),
            SortKey::new(canonical),
        )
        .with_reading(Reading::new(reading.as_str()))
    }
}
