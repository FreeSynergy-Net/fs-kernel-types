//! The three kits of ADR 0098: person reference, wall-clock time, measure.
//!
//! Pattern: Value Object – each kit is one `const`; a new kit is a new `const` and a line in [`ALL`].

use super::{Kit, KitField};
use crate::person::PERSON_ART_WORDS;
use crate::types_capnp::BasicType as B;

/// The standard of the base kind `Object`.
pub const OBJECT_STANDARD: &str = "https://www.w3.org/TR/activitystreams-core/#h-object";

/// The words of the `kind` field of [`WALL_TIME`] (the list and order of the tasks `DUE_KIND`).
pub const WALL_TIME_KINDS: &[&str] = &["date", "timed", "floating"];

/// A reference to a person (AS2 `id`, ADR 0085): id, what it points at, the frozen copy of an issued document.
pub const PERSON_REF: Kit = Kit::new(
    "person_ref",
    "https://www.w3.org/TR/activitystreams-core/#h-object",
    "application/activity+json",
    &[
        KitField::new(
            "id",
            B::Reference,
            "https://www.w3.org/TR/activitystreams-core/#h-object",
        )
        .required(),
        KitField::new(
            "art",
            B::Choice,
            "https://www.w3.org/TR/activitystreams-vocabulary/#actor-types",
        )
        .required()
        .choices(PERSON_ART_WORDS),
        KitField::new("abzug", B::ObjectId, "ADR 0085: issued = frozen"),
    ],
);

/// A wall-clock time with its zone state (RFC 8984 section 4.7.1 and 4.7.2).
pub const WALL_TIME: Kit = Kit::new(
    "wall_time",
    "https://www.rfc-editor.org/rfc/rfc8984#section-4.7.1",
    "application/jscalendar+json",
    &[
        KitField::new(
            "kind",
            B::Choice,
            "https://www.rfc-editor.org/rfc/rfc8984#section-4.7.1",
        )
        .required()
        .choices(WALL_TIME_KINDS),
        KitField::new(
            "local",
            B::LocalDateTime,
            "https://www.rfc-editor.org/rfc/rfc8984#section-1.4.4",
        ),
        KitField::new(
            "date",
            B::Date,
            "https://www.rfc-editor.org/rfc/rfc3339#section-5.6",
        ),
        KitField::new(
            "zone",
            B::TimeZone,
            "https://www.rfc-editor.org/rfc/rfc8984#section-4.7.2",
        ),
        KitField::new(
            "zone_assumed",
            B::Flag,
            "ADR 0085: zone assumed from the device",
        )
        .required(),
    ],
);

/// A quantity or an amount of money (money is a currency unit, ISO 4217; ADR 0086 addendum).
pub const MEASURE: Kit = Kit::new(
    "measure",
    "ADR 0086 addendum: whole number in the smallest unit",
    "application/vnd.freesynergy.measure",
    &[
        KitField::new(
            "value",
            B::Integer,
            "ADR 0086 addendum: whole number in the smallest unit",
        )
        .required(),
        KitField::new("scale", B::Whole, "ADR 0086 addendum: scale of Decimal").required(),
        KitField::new(
            "unit",
            B::Text,
            "ISO 4217 / UN/ECE Recommendation 20 (UnitRef)",
        )
        .required(),
    ],
);

/// The base kind `Object` of every kind (AS2 `Object`): what every object has. Not a storage group, so not in [`ALL`];
/// the description is made from it by `BaseKinds`. Only ever appended; the program sets every field itself.
pub const OBJECT: Kit = Kit::new(
    "object",
    OBJECT_STANDARD,
    "application/activity+json",
    &[
        KitField::new("id", B::ObjectId, OBJECT_STANDARD)
            .required()
            .read_only()
            .label("object.id"),
        KitField::new(
            "published",
            B::DateTime,
            "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-published",
        )
        .read_only()
        .label("object.published"),
        KitField::new(
            "updated",
            B::DateTime,
            "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-updated",
        )
        .read_only()
        .label("object.updated"),
    ],
);

/// Every kit this version knows.
pub const ALL: &[&Kit] = &[&PERSON_REF, &WALL_TIME, &MEASURE];
