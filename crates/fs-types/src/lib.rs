//! FreeSynergy basic types and type descriptions (ADR 0066, schema `schema/types.capnp` in this crate).
//!
//! * Basic types: [`BasicValue`] with one value object per kind ([`Text`], [`EmailAddress`], [`Name`], [`Address`],
//!   [`Place`], [`Date`], [`Language`], [`Link`], [`Image`], [`Key`], [`Choice`], [`Keywords`], [`Reference`] …): they
//!   check, normalise and suggest. [`BasicRules`] reaches them by [`BasicType`] alone.
//! * Type description: [`TypeDescription`] (fields, commands), the trait [`DescribesType`] a program implements for each
//!   data type it owns, and [`TypeRegistry`] that collects them and answers the `TypeCatalog` contract.
//!
//! * Since 0.0.5: [`Time`] (time of day, RFC 3339 `partial-time`) and [`Color`] (CSS Color Level 4 hex, sRGB with alpha).
//!
//! * Next version (unreleased): [`TimeZoneName`] (IANA tz database name, checked against `jiff-tzdb`; basic type `timeZone`).
//!
//! * Shared types of the topic crates (ADR 0085): [`Utc`], [`LocalDateTime`], [`Zone`], [`PersonRef`], [`PersonArt`], [`Attendee`],
//!   [`ContactAddress`], [`ObjectId`], [`Revision`], [`MediaType`], [`FileRef`], [`Page`], [`PageCursor`],
//!   [`Capabilities`], [`Problem`] (DESIGN.md, "Shared types").
//! * Positions (v0.0.24): [`GeoPoint`] (the coordinate), [`PositionFix`] with [`FixSource`] and [`AccuracyLevel`] (origin, time, blur).
//! * Named place (v0.0.25): [`Location`] (JSCalendar `Location`: optional name, description, types, coordinates, relativeTo, timeZone, address, links) with [`LocationParts`].
//!
//! * Next version (unreleased): [`Decimal`] (exact decimal, `i64` and scale, `rust_decimal` inside), [`Measure`] (number and [`UnitRef`]; money is a currency unit), [`TimeSpec`] and [`TimeSpan`], with [`Rounding`] and [`MathProblem`] for calculating.
//!
//! * Activity words (unreleased): [`ActivityKind`], the `ActivityStreams` 2.0 activity types; [`ObjectId`] is the one
//!   object id (features `serde`, `v7`).
//!
//! * Names of a contract: [`contract_name`] ([`CheckedName`], [`KindName`], [`KindKey`], [`CommandKey`], [`CommandWord`], [`ProviderName`]; feature `conformance`: its check `check_name`).
//!
//! * Value kinds: [`value_kind`] ([`ValueKind`], [`ValueKindName`], [`ValueKinds`]; feature `conformance`: its checks).
//!
//! * Profile reference and provenance (unreleased): [`PersonProfileRef`] (one person profile, never the account) and [`Provenance`] with [`Origin`] (where a fact came from).
//! * Field states (unreleased): [`field_states`] types [`FieldStates`] (inherit, own, empty; the owner's form), [`Resolved`] (values only, for readers), [`TemplateRule`] (per sort); feature `conformance`: the check `kit::field_states::run`.
//!
//! * Kits (ADR 0098): [`kit`] ([`kit::Kit`], [`kit::KitField`], the kits `PERSON_REF`, `WALL_TIME`, `MEASURE`).
//!
//! * Text objects: [`variants`] ([`Variants`], one thing with all its variants inside) and its first kind, a text with all
//!   its languages ([`Translated`], [`TextObject`]); feature `conformance`: the check `kit::variants::run`.
//!
//! * Media (unreleased): the axis [`Medium`] (`Axis::when_missing`: [`WhenMissing`]), [`Depiction`] (a work's media by medium, [`MediaRef`]),
//!   [`MediaCatalog`] (the medium entries as data), [`Model`] (glTF 2.0) and the kits `kit::MEDIA_OBJECT`, `IMAGE_OBJECT`,
//!   `AUDIO_OBJECT`, `VIDEO_OBJECT`.
//!
//! * Trade goods (unreleased, TP-1): [`Gtin`] (GTIN-8/12/13/14, GS1 check digit, one 14-digit value; [`GtinScope`] says global or restricted),
//!   the basic type `gtin`, the base kit `kit::RESOURCE_SPECIFICATION` (kind `ResourceSpecification`, extends `Object`), [`SpecificationRef`]
//!   (a reference proven to name a specification kind) and [`Quantity::scaled`] (exact scaling on a ratio scale only).
//!
//! * Secrets and icons (unreleased, 0.1.15): the basic word `secret` ([`SecretText`], never shown) and [`IconName`] (one checked freedesktop-style icon name, [`IconNameProblem`]).
//!
//! * Record address and whole edits: [`RecordAddress`] (`freesynergy://…?id=…`), [`WholeEdit`] / [`FieldChange`] / [`RecordEdit`] beside
//!   [`FieldEdit`], the basic word `inlineText` with the field data [`AllowedMarks`] and [`Targets`].
//!
//! * Interface name and version (`name@x.y.z`, `name@<req>`; `semver` reads the numbers): [`interface`].
//! * Contact values: [`values`] ([`EmailAddress`], [`PhoneNumber`], [`ValueProblem`], trait [`ContactValue`]), valid on construction.
//! * Failures as codes (first change after `v0.0.1`): [`coded`] ([`coded::ErrorCode`], [`coded::Coded`], [`coded::Code`], [`coded::Param`]); a code with typed parameters, never a sentence (ADR 0057).
//! * Wire form: [`types_capnp`] (generated, committed; ADR 0040); [`SCHEMA_DIR`] is where the schema file lives, for crates that import it.
//!
//! Pattern: Registry (rules by kind, descriptions by name), Value object, Adapter (to the free crates and to the wire
//! form). Where it lives and why: `DESIGN.md`.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

/// The directory that holds `types.capnp` in this crate's source tree (a dependent crate that reads this crate from a
/// git checkout gets the path of that checkout). Use it as the import path of a schema compiler, with
/// `import "/types.capnp"` in the schema that needs the basic types. See the README, "Using the schema".
pub const SCHEMA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/schema");

#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic, unused_parens, dead_code, missing_docs)]
pub mod types_capnp;
#[cfg(feature = "check-cases")]
pub mod check_cases;
pub mod coded;
pub mod contract_name;
pub mod interface;
pub mod kernel_object;
pub mod values;

mod address;
mod alert;
mod calendar_span;
mod change_origin;
mod choice;
mod clock;
mod color;
mod contact;
pub mod cost;
mod datetime;
mod day_part;
mod decimal;
mod decimal_math;
mod dependency_relation;
pub mod describe;
mod duration;
mod field_states;
mod fix;
mod geo;
mod gltf_model;
mod gtin;
mod gtin_scope;
mod icon_name;
mod ids;
mod image;
mod import_origin;
mod iri;
mod key;
mod keywords;
mod kind;
pub mod kit;
mod language;
mod location;
mod location_parts;
mod math_problem;
mod measure;
mod media_type_name;
mod moment;
mod name;
mod number;
mod paging;
mod person;
mod person_profile_ref;
mod place;
mod problem;
mod provenance;
mod quantity;
mod rank;
mod rank_scheme;
mod record_address;
mod recurrence_rule;
mod rule;
mod scheme;
mod secret;
mod secret_id;
mod secret_text;
pub mod shows;
mod specification_ref;
pub mod synonyms;
mod text;
mod text_object;
mod time_of_day;
mod time_spec;
mod time_zone;
mod translated;
mod ucum_code;
mod unit;
mod value;
pub mod value_kind;
pub mod variants;
mod verb;

pub use address::Address;
pub use alert::{Alert, AlertAction, AlertBase, Trigger};
pub use calendar_span::CalendarSpan;
pub use change_origin::ChangeOrigin;
pub use choice::Choice;
pub use clock::{Clock, FixedClock, Monotonic, SystemClock, SystemMonotonic};
pub use color::Color;
pub use contract_name::{
    COMMAND_KEY_MAX, COMMAND_WORD_MAX, CheckedName, CommandKey, CommandWord, DIMENSION_NAME_MAX,
    DimensionName, KIND_KEY_MAX, KIND_NAME_MAX, KindKey, KindName, MARK_NAME_MAX, MEDIUM_NAME_MAX,
    MarkName, MediumName, PROVIDER_NAME_MAX, ProviderName, SAMPLE_SOURCE_MAX, SampleSource,
    WORKFLOW_NAME_MAX, WorkflowName,
};
pub use cost::{
    COST_KIND_ENTRIES, COST_KIND_NAME_MAX, ConvertInDimension, Cost, CostKind, CostKindName,
    CostKindRow, CostKinds, CostProblem, EntrySteps, RoleRef, RowField, SameUnitOnly,
    SensitivityName, SumRule, SumRuleName, cost_dimensions, shipped_cost_kinds,
};
pub use datetime::{Date, DateTime};
pub use day_part::{DAY_PART_WORDS, DayPart};
pub use decimal::Decimal;
pub use decimal_math::Rounding;
pub use dependency_relation::{DEPENDENCY_RELATIONS, DependencyRelation};
pub use describe::{
    AllowedMarks, BaseKinds, ChecksWhole, CommandDescription, CommandKind, DescribesType,
    DescriptionProblem, Edit, FieldChange, FieldDescription, FieldEdit, FieldPath, KindSheet,
    PartValue, Piece, PublishedKinds, RecordEdit, RecordIssue, RecordProblem, Targets,
    TypeDescription, TypeRegistry, WholeChecks, WholeEdit, WholeValue, Widening,
};
pub use duration::Duration;
pub use field_states::{
    FieldState, FieldStateProblem, FieldStates, Resolved, Sensitivity, StartState, TemplateRule,
};
pub use fix::{AccuracyLevel, FixSource, PositionFix};
pub use geo::GeoPoint;
pub use gltf_model::Model;
pub use gtin::{GTIN_LENGTHS, Gtin};
pub use gtin_scope::{GtinScope, RESTRICTED_GTIN8_FIRST, RESTRICTED_PREFIXES};
pub use icon_name::{ICON_NAME_MAX, IconName, IconNameProblem};
pub use ids::{FileRef, MediaType, ObjectId, Revision};
pub use image::Image;
pub use import_origin::{ImportOrigin, OriginChannel};
pub use iri::{Link, Reference};
pub use key::Key;
pub use keywords::Keywords;
pub use kind::{AddressKind, NameKind};
pub use language::Language;
pub use location::{Location, RelativeTo};
pub use location_parts::LocationParts;
pub use math_problem::MathProblem;
pub use measure::Measure;
pub use media_type_name::MediaTypeName;
pub use moment::{LocalDateTime, Utc, Zone, ZoneKind};
pub use name::Name;
pub use number::{Flag, Integer, Whole};
pub use paging::{Capabilities, Page, PageCursor, PageRequest, PageSize, Problem};
pub use person::{Attendee, ContactAddress, PERSON_ART_WORDS, PersonArt, PersonRef};
pub use person_profile_ref::PersonProfileRef;
pub use place::Place;
pub use problem::TypeProblem;
pub use provenance::{Origin, Provenance};
#[cfg(feature = "ucum")]
pub use quantity::UcumTable;
pub use quantity::{
    AffineScale, CURRENCY_DIMENSION, Difference, Dimension, Dimensions, Exact, LinearScale,
    LogarithmicScale, Quantity, QuantityProblem, Scale, ScaleName, UnitFactor, UnitTable,
};
pub use rank::{Placement, RANK_TEXT_MAX, Rank};
pub use rank_scheme::{NoRoom, RankScheme};
pub use record_address::{AddressSite, RECORD_SCHEME, RecordAddress};
pub use recurrence_rule::{ByMonth, Frequency, NDay, RecurrenceRule, RuleEnd, Skip, Weekday};
pub use rule::{BasicRules, Rule};
pub use scheme::{NEVER_ALLOWED, SchemeName, SchemePolicy, SchemeProblem};
pub use secret::Secret;
pub use secret_id::SecretId;
pub use secret_text::{SECRET_MARKER, SECRET_MAX, SecretText};
pub use shows::{
    DecimalSeparator, DisplayText, Formats, MachineForm, NeutralFormats, PluralCategory, Reading,
    ShowHow, ShowLength, Shows, SortKey,
};
pub use specification_ref::{SpecificationProblem, SpecificationRef};
pub use synonyms::{SynonymKinds, SynonymProblem, SynonymTable, SynonymWord, Synonymous, Synonyms};
pub use text::{MultilineText, Text};
pub use text_object::TextObject;
pub use time_of_day::Time;
pub use time_spec::{TimeSpan, TimeSpec};
pub use time_zone::TimeZoneName;
pub use translated::{Line, Prose, Translated};
pub use types_capnp::{BasicType, Lineage};
pub use ucum_code::{UCUM_CODE_MAX, UcumCode};
pub use unit::{CurrencyCode, EceCode, UnitRef};
pub use value::BasicValue;
pub use value_kind::{
    BasicKind, Canonical, Choices, Count, Held, Part, PartName, StandardName, ValueKind,
    ValueKindName, ValueKinds, WholeKind, Written,
};
pub use values::{ContactValue, EmailAddress, PhoneNumber, ValueProblem};
pub use variants::{
    AlreadyNamed, Axis, Chain, CommonSet, CommonSets, Coverage, Depiction, DuplicateMedium,
    Fallback, LanguageChain, Lookup, MEDIUM_ENTRIES, MediaCatalog, MediaRef, Medium, MediumEntry,
    NameProblem, Namespace, ObjectName, Override, Reason, Ref, Required, Shown, Surroundings, Used,
    Variants, WhenMissing,
};
pub use verb::ActivityKind;
