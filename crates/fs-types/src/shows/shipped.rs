//! The languages whose rules ship with the standard [`super::Formats`] kind, from `data/shows.toml`.
//!
//! Pattern: Registry – the list is data in this crate, read once; an adapter compiles the CLDR data of exactly these.

use std::sync::OnceLock;

use crate::{BasicValue, Language};

const DATA: &str = include_str!("../../data/shows.toml");

/// The shipped languages, in the order of the data.
#[must_use]
pub fn shipped_languages() -> &'static [Language] {
    static LANGUAGES: OnceLock<Vec<Language>> = OnceLock::new();
    LANGUAGES.get_or_init(|| read(DATA))
}

/// The `tag` of every `[[language]]` block. The data is part of this crate, and the test of the shipped list proves
/// that no block is lost here.
fn read(data: &str) -> Vec<Language> {
    let table: toml::Table = data.parse().unwrap_or_default();
    table
        .get("language")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|block| block.get("tag")?.as_str())
        .filter_map(|tag| Language::parse(tag).ok())
        .collect()
}
