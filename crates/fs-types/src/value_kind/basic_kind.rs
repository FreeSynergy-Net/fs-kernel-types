//! The leaf: a basic type as a value kind.
//!
//! Pattern: Adapter - [`BasicType`] and its [`Rule`](crate::Rule) behind [`ValueKind`]; no check is written twice.

use std::sync::LazyLock;

use super::{Canonical, Part, StandardName, ValueKind, ValueKindName, Written};
use crate::types_capnp::BasicType;
use crate::{BasicRules, CheckedName, TypeProblem};

/// The standard of each basic type, as the comments of `types.capnp` name it.
const STANDARDS: &[(BasicType, &str)] = &[
    (BasicType::Text, "Unicode NFC (UAX #15), one line"),
    (BasicType::MultilineText, "Unicode NFC (UAX #15)"),
    (BasicType::Email, "RFC 5322 addr-spec"),
    (BasicType::Phone, "ITU-T E.164"),
    (BasicType::Name, "RFC 9553 Name"),
    (BasicType::Address, "RFC 9553 Address"),
    (BasicType::Place, "RFC 5870"),
    (BasicType::Date, "RFC 3339 full-date"),
    (BasicType::DateTime, "RFC 3339 date-time"),
    (BasicType::Language, "BCP 47"),
    (BasicType::Link, "RFC 3986"),
    (BasicType::Image, "ActivityStreams 2.0 Image"),
    (BasicType::Key, "RFC 9580 fingerprint"),
    (BasicType::Choice, "RFC 8984 enumerated value"),
    (BasicType::Keywords, "RFC 9553 keywords"),
    (BasicType::Reference, "ActivityStreams 2.0 id"),
    (BasicType::Integer, "XML Schema 1.1 long"),
    (BasicType::Duration, "RFC 8984 Duration"),
    (BasicType::Flag, "XML Schema 1.1 boolean"),
    (BasicType::Whole, "XML Schema 1.1 nonNegativeInteger"),
    (BasicType::Time, "RFC 3339 partial-time"),
    (BasicType::Color, "CSS Color Level 4 hex"),
    (BasicType::TimeZone, "IANA Time Zone Database"),
    (BasicType::LocalDateTime, "RFC 8984 LocalDateTime"),
    (BasicType::ObjectId, "RFC 9562 UUIDv7"),
    (BasicType::InlineText, "ActivityStreams 2.0 content and tag"),
    (BasicType::Measure, "Valueflows Measure"),
    (BasicType::MediaType, "RFC 6838 media type"),
    (BasicType::Gtin, "GS1 GTIN"),
    (BasicType::Secret, "one line as typed, never shown"),
    (BasicType::Line, "ActivityStreams 2.0 nameMap"),
    (BasicType::Prose, "ActivityStreams 2.0 contentMap"),
];

static LEAVES: LazyLock<Vec<BasicKind>> = LazyLock::new(|| {
    STANDARDS
        .iter()
        .filter_map(|&(basic, standard)| {
            Some(BasicKind {
                basic,
                name: ValueKindName::basic(basic)?,
                standard: StandardName::parse(standard).ok()?,
            })
        })
        .collect()
});

static RULES: LazyLock<BasicRules> = LazyLock::new(BasicRules::standard);

/// Pattern: Composite (leaf) - the value kind of one basic type. There is none for [`BasicType::Unknown`].
///
/// The leaf `choice` has no list of its own (the list belongs to the [`Part`]): checked alone it answers `Empty` for
/// nothing and `NotInList` for every other text.
///
/// `inlineText` names a whole: its leaf refuses every text with `NotALeaf`; the whole `InlineText` (its parts and
/// checks) is brought by the text module.
#[derive(Debug)]
pub struct BasicKind {
    basic: BasicType,
    name: ValueKindName,
    standard: StandardName,
}

impl BasicKind {
    /// The one leaf of `kind`; `None` for [`BasicType::Unknown`].
    #[must_use]
    pub fn of(kind: BasicType) -> Option<&'static Self> {
        LEAVES.iter().find(|leaf| leaf.basic == kind)
    }

    /// The rule of this basic type, with the list of the part that asks.
    pub(super) fn check_with(
        &self,
        written: &Written,
        choices: &[String],
    ) -> Result<Canonical, TypeProblem> {
        RULES
            .check(self.basic, written.as_str(), choices)
            .map(Canonical::of_checked)
    }
}

impl ValueKind for BasicKind {
    fn name(&self) -> &ValueKindName {
        &self.name
    }

    fn standard(&self) -> &StandardName {
        &self.standard
    }

    fn parts(&self) -> &[Part] {
        &[]
    }

    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem> {
        self.check_with(written, &[])
    }
}
