//! `ActivityKind`: the `ActivityStreams` 2.0 activity words every log, command and change uses (ADR 0020).
//!
//! Pattern: Value object — a closed list of words of a standard; the word itself is the wire and database form.
//! `strum` writes the one table between word and value, so there is no second one by hand.

use strum::VariantArray;

use crate::TypeProblem;

/// An `ActivityStreams` 2.0 activity type. The word ([`ActivityKind::as_str`]) is spelled exactly as in the
/// vocabulary. A word that is not in this list is refused with [`TypeProblem::NotInList`], never read as another
/// one; a reader that must keep it keeps the text.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::VariantArray,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[strum(parse_err_ty = TypeProblem, parse_err_fn = unknown_word)]
#[non_exhaustive]
pub enum ActivityKind {
    /// Object created (changes state).
    Create,
    /// Object updated (changes state).
    Update,
    /// Object deleted (changes state).
    Delete,
    /// AS2 `Add`.
    Add,
    /// AS2 `Remove`.
    Remove,
    /// AS2 `Offer`.
    Offer,
    /// AS2 `Accept`.
    Accept,
    /// AS2 `Reject`.
    Reject,
    /// Revert of another activity (changes state).
    Undo,
    /// AS2 `Read`.
    Read,
    /// AS2 `Invite` (subtype of `Offer`).
    Invite,
    /// AS2 `TentativeAccept` (subtype of `Accept`).
    TentativeAccept,
    /// AS2 `Join`.
    Join,
    /// AS2 `Leave`.
    Leave,
    /// AS2 `Like`.
    Like,
    /// AS2 `Move`.
    Move,
}

fn unknown_word(_: &str) -> TypeProblem {
    TypeProblem::NotInList
}

impl ActivityKind {
    /// Every word of the list, for a table that has to name them all.
    pub const ALL: &'static [Self] = <Self as VariantArray>::VARIANTS;

    /// The word (wire and database form).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.into()
    }

    /// Whether an activity of this kind changes the state of its object (and can be undone).
    #[must_use]
    pub fn changes_state(self) -> bool {
        matches!(
            self,
            Self::Create | Self::Update | Self::Delete | Self::Undo
        )
    }
}
