//! `check_cases`: the shared accept/refuse cases of the value checkers, as data (test equipment, feature `check-cases`).
//!
//! Pattern: Registry of test data – one TOML text per checker. A case has `input`, optional `locale`, `verdict` (`accept` or
//! `refuse`), `canonical` (the stored text when accepted; `canonical_ascii` for an e-mail address), `reason` (the refusal word when
//! refused) and `note`. The checker of THIS crate is the oracle; the checker that takes a value type over must give the same answers
//! byte for byte, and every difference is its own reviewed row. There is one copy: it moves with each checker when the count is 0.

macro_rules! cases {
    ($($name:literal => $file:literal),* $(,)?) => {
        /// Every file as `(checker name, TOML text)`.
        pub const ALL: &[(&str, &str)] = &[$(($name, include_str!(concat!("../check-cases/", $file)))),*];
    };
}

cases! {
    "date" => "date.toml",
    "datetime" => "datetime.toml",
    "decimal" => "decimal.toml",
    "email" => "email.toml",
    "geo" => "geo.toml",
    "gtin" => "gtin.toml",
    "language" => "language.toml",
    "media-type" => "media-type.toml",
    "phone" => "phone.toml",
    "unit" => "unit.toml",
    "zone" => "zone.toml",
}

/// The TOML text of one checker's cases.
#[must_use]
pub fn of(name: &str) -> Option<&'static str> {
    ALL.iter().find(|(n, _)| *n == name).map(|(_, text)| *text)
}
