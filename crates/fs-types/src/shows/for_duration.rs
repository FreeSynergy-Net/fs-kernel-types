//! [`Shows`] for [`Duration`].
//!
//! Pattern: Strategy – the span's kind of [`Shows`]; sorts by the length of the span, whatever units it was written in.

use super::{MachineForm, Presentation, Reading, ShowHow, ShowLength, Shows, SortKey};
use crate::{BasicValue, Duration};

impl Shows for Duration {
    fn show(&self, how: &ShowHow) -> Presentation {
        let formats = how.formats();
        let text = formats.duration(self, how.length(), how.language());
        let reading = formats.duration(self, ShowLength::Long, how.language());
        // 40 digits hold the largest span (u64 weeks in nanoseconds), so the key has a fixed width.
        let sort = format!("{:040}", self.total_nanoseconds());
        Presentation::new(text, MachineForm::new(self.canonical()), SortKey::new(sort))
            .with_reading(Reading::new(reading.as_str()))
    }
}
