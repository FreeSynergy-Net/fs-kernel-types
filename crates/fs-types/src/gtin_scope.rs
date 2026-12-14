//! `GtinScope`: whether a GTIN names the same goods everywhere, or only where its issuer says.
//!
//! Pattern: Value object - the answer of the GS1 rule on restricted circulation numbers (trait review P1). The prefix lists
//! are facts of the GS1 standard (section 7a.10: a fact fixed by a standard may stand in code), kept as data in this one file.

/// The GS1 prefixes (the first two digits of the GTIN-13 form) of restricted circulation: 02 variable measure, 04 and 05 in-store
/// and coupons (the UPC number systems 2, 4 and 5 read as GTIN-13), 20 to 29 in-store, 98 and 99 coupons and refunds.
/// Source: the trait review of TP-1 (advisor view P1); the primary text of the GS1 General Specifications is card G-P1.
pub const RESTRICTED_PREFIXES: &[&str] = &[
    "02", "04", "05", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "98", "99",
];

/// The first digits of a GTIN-8 that are restricted circulation numbers (RCN-8).
pub const RESTRICTED_GTIN8_FIRST: &[char] = &['0', '2'];

/// Where a GTIN is valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum GtinScope {
    /// One company issued it for its goods: the same number is the same goods in every shop. Two sellers may share one product record.
    Global,
    /// A store or region issued it (variable weight, in-store, coupon): the same number repeats across issuers and means
    /// different goods. It belongs to the seller's own product, never to a shared one.
    Restricted,
}

impl GtinScope {
    /// The word of the catalog data.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Restricted => "restricted",
        }
    }

    /// The scope of the 14 digits of a normalised GTIN (indicator digit first, then the GTIN-13 body). When the five digits after the
    /// indicator are zero the body holds a GTIN-8 (alone, or wrapped in a GTIN-14 of any indicator), read by its first digit at
    /// position 6; otherwise the prefix is the two digits after the indicator. The indicator digit never takes part.
    pub(crate) fn of_digits(digits: &str) -> Self {
        let restricted = if digits[1..6].bytes().all(|b| b == b'0') {
            digits[6..].starts_with(RESTRICTED_GTIN8_FIRST)
        } else {
            RESTRICTED_PREFIXES.contains(&&digits[1..3])
        };
        if restricted {
            Self::Restricted
        } else {
            Self::Global
        }
    }
}
