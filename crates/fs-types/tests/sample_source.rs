//! `SampleSource`: two or more dotted lower-case parts, the first byte of each a letter.
//!
//! Pattern: Specification (the conformance check run by the test of each implementor).
#![cfg(feature = "conformance")]

use fs_kernel_types::contract_name::{SAMPLE_SOURCE_MAX, SampleSource, check_name};
use fs_kernel_types::{CheckedName, TypeProblem};

#[test]
fn sample_source_passes_the_check_of_checked_names() {
    let longest = format!("a.{}", "b".repeat(SAMPLE_SOURCE_MAX - 2));
    let longer = format!("{longest}b");
    let good = [
        "drawing.sample",
        "picture.sample",
        "sound.sample",
        "events.sample",
        "a-1.b2.c",
        &longest,
    ];
    let mut bad: Vec<(&str, TypeProblem)> = [
        "sample",
        "a.",
        ".a",
        "a..b",
        "1a.b",
        "a.1b",
        "-a.b",
        "a.-b",
        "A.b",
        "a.B",
        "a_b.c",
        "a b.c",
        "nét.sample",
        "a.b\n",
    ]
    .iter()
    .map(|t| (*t, TypeProblem::Character))
    .collect();
    bad.push((&longer, TypeProblem::TooLong));
    assert_eq!(check_name::<SampleSource>(&good, &bad), []);
}

#[test]
fn sample_source_reads_back_as_written() {
    let s = SampleSource::parse("picture.sample").unwrap();
    assert_eq!(s.as_str(), "picture.sample");
    assert_eq!(s.to_string(), "picture.sample");
    assert_eq!(SampleSource::parse(""), Err(TypeProblem::Empty));
}
