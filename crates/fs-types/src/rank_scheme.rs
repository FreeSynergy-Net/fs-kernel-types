//! `RankScheme`: the way new ranks are made, and `NoRoom`, its typed refusal.
//!
//! Pattern: Strategy – one trait for the way a [`Rank`] is made for a [`Placement`]; a new way is a new object and nothing existing
//! changes. Deviation: none. The order space belongs to [`Rank`], not to a scheme (CUT-rank R1), so schemes can be swapped
//! or mixed; the conformance kit (`kit::rank_scheme`, feature `conformance`) is run by every implementor.

use std::fmt;

use crate::{Placement, Rank};

/// There is no rank for the wished place. Only two cases: `Between(a, b)` with `a` not below `b`, or no rank in the scheme's
/// alphabet fits the place within [`crate::RANK_TEXT_MAX`] (the key space is used up). A scheme never refuses a rank because it
/// did not make it itself: the order is the value's (CUT-rank R1). A refusal, never a panic (R3).
///
/// A scheme whose alphabet cannot place next to the ranks of another is not swappable with it; the cross row of the kit
/// (`rank_schemes_cross_kit`) is the proof that two schemes are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct NoRoom;

impl NoRoom {
    /// The refusal. A scheme outside this crate builds it with this (the type is `#[non_exhaustive]`, so a struct expression
    /// is not possible there).
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl fmt::Display for NoRoom {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("no rank fits the wished place")
    }
}

impl std::error::Error for NoRoom {}

/// Makes a [`Rank`] for a [`Placement`] in the one order space of the byte-compared rank text.
pub trait RankScheme {
    /// A rank that sorts where `placement` says: `First` the start rank of an EMPTY list (a scheme has no list: in a list with ranks ask `Before(lowest)`), `After(a)` above `a` and below
    /// everything above `a`, `Before(b)` the mirror, `Between(a, b)` strictly between (`a` below `b`).
    ///
    /// Every scheme must place next to every [`Rank`], whoever made it; schemes with different alphabets are therefore not
    /// swappable, and the cross row of the kit (`kit::rank_scheme::rank_schemes_cross_kit`) is the proof that two schemes are.
    ///
    /// # Errors
    /// [`NoRoom`] only as described there; it never panics.
    fn place(&self, placement: &Placement) -> Result<Rank, NoRoom>;
}
