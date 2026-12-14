//! `Gtin`: a Global Trade Item Number (GTIN-8, -12, -13 or -14), checked once, kept as one number.
//!
//! Pattern: Value object, parse at the edge (`BasicValue`) - the length, the digits and the GS1 check digit are checked when
//! the text is read; a `Gtin` in hand is always right. The check digit itself is the crate `gtin-validate` (MIT or Apache-2.0),
//! behind this type. It is kept NORMALISED as the 14-digit form (left zero-padded, as GS1 defines the padding), so `00012345678905`
//! and `012345678905` are one value; `Display` and `canonical` give the shortest of the four forms.

use gtin_validate::gtin14;

use crate::types_capnp::BasicType;
use crate::{BasicValue, GtinScope, TypeProblem};

/// The lengths a GTIN is written in (GS1 General Specifications).
pub const GTIN_LENGTHS: [usize; 4] = [8, 12, 13, 14];

/// The width of the normalised form.
const WIDTH: usize = 14;

/// A GTIN: one number, equal whatever length it was written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Gtin(u64);

impl Gtin {
    /// The normalised 14 digits.
    #[must_use]
    pub fn digits14(&self) -> String {
        format!("{:0WIDTH$}", self.0)
    }

    /// The shortest of the four written forms that holds the number (`012345678905` stays a GTIN-12).
    #[must_use]
    pub fn shortest(&self) -> String {
        let full = self.digits14();
        let length = GTIN_LENGTHS
            .into_iter()
            .find(|&n| full[..WIDTH - n].bytes().all(|b| b == b'0'))
            .unwrap_or(WIDTH);
        full[WIDTH - length..].to_owned()
    }

    /// Whether the number names the same goods everywhere ([`GtinScope::Global`]) or only where its issuer says.
    #[must_use]
    pub fn scope(&self) -> GtinScope {
        GtinScope::of_digits(&self.digits14())
    }
}

impl BasicValue for Gtin {
    const KIND: BasicType = BasicType::Gtin;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if !GTIN_LENGTHS.contains(&t.len()) || !t.bytes().all(|b| b.is_ascii_digit()) {
            return Err(TypeProblem::BadGtin);
        }
        // A check digit does not change when zeros are added on the left, so one check over 14 digits serves all four lengths.
        let padded = format!("{t:0>WIDTH$}");
        if !gtin14::check(&padded) {
            return Err(TypeProblem::BadGtinCheckDigit);
        }
        padded
            .parse()
            .map(Self)
            .map_err(|_| TypeProblem::BadGtin)
    }

    fn canonical(&self) -> String {
        self.shortest()
    }
}

impl std::fmt::Display for Gtin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.shortest())
    }
}
