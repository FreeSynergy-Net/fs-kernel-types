//! `DayPart`: the words round-trip and nothing else is a part.
//! Pattern: Conformance rows.

use fs_kernel_types::{DAY_PART_WORDS, DayPart};

#[test]
fn the_words_round_trip_and_nothing_else_is_a_part() {
    for part in [DayPart::Day, DayPart::CivilTwilight, DayPart::Night] {
        assert_eq!(DayPart::from_word(part.word()), Some(part));
    }
    assert_eq!(DAY_PART_WORDS.len(), 3);
    for other in ["", "Day", "dusk", "civil twilight"] {
        assert_eq!(DayPart::from_word(other), None, "{other:?}");
    }
}
