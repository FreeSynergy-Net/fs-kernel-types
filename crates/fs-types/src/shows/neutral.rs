//! [`NeutralFormats`]: the canonical text for every reader.
//!
//! Pattern: Null Object – the [`super::Formats`] kind that needs no data; every default method answers ISO.

use super::Formats;

/// Pattern: Null Object – no locale knowledge: shows the canonical (ISO) text, in every language. The standard until
/// the ICU adapter is installed; also the reference of the conformance kit.
#[derive(Clone, Copy, Debug, Default)]
pub struct NeutralFormats;

impl Formats for NeutralFormats {}
