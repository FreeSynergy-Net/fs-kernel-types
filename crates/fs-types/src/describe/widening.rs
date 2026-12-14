//! `Widening`: what a kind may NOT do to an inherited field.
//!
//! Pattern: Value Object (closed set) – the refused changes of the narrowing rule (cut module sheet, D4). One enum in ONE
//! place (§7a.2 allows a small closed set); the rule itself lives in `FieldDescription::narrows`, which names each variant.

/// One way a restated field is wider than the inherited one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Widening {
    /// The basic type differs.
    Basic,
    /// Single and multiple differ.
    Multiple,
    /// A read-only field made editable.
    ReadOnlyToEditable,
    /// A required field made optional.
    RequiredToOptional,
    /// A `choice` with a key the inherited one does not list.
    MoreChoices,
    /// A `reference` with another or no target where the inherited one has one.
    WiderTarget,
    /// An `inlineText` allowing a mark kind the inherited one does not.
    MoreMarks,
    /// An `inlineText` allowing a mention target the inherited one does not.
    MoreTargets,
    /// A `measure` with another dimension than the inherited one.
    DimensionChanged,
    /// A `measure` that drops the dimension the inherited one has.
    DimensionDropped,
}

impl Widening {
    /// A stable code for logs and tests.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Multiple => "multiple",
            Self::ReadOnlyToEditable => "read-only-to-editable",
            Self::RequiredToOptional => "required-to-optional",
            Self::MoreChoices => "more-choices",
            Self::WiderTarget => "wider-target",
            Self::MoreMarks => "more-marks",
            Self::MoreTargets => "more-targets",
            Self::DimensionChanged => "dimension-changed",
            Self::DimensionDropped => "dimension-dropped",
        }
    }
}
