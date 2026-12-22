//! `RankScheme`: the way new ranks are made, and `NoRoom`, its typed refusal.
//!
//! Pattern: Strategy – one trait for the way a [`Rank`] is made for a [`Placement`]; a new way is a new object and nothing existing
//! changes. Deviation: none. The order space belongs to [`Rank`], not to a scheme (CUT-rank R1), so schemes can be swapped
//! or mixed; the conformance kit (`kit::rank_scheme`, feature `conformance`) is run by every implementor.

use std::fmt;

use crate::{Placement, Rank};

/// There is no rank for the wished place: the two ranks of a `Between` are in the wrong order or equal, the one rank given
/// cannot be placed next to (the ends of the order, a rank the scheme does not know), or the key space is used up. A refusal, never
/// a panic (CUT-rank R3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct NoRoom;

impl fmt::Display for NoRoom {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("no rank fits the wished place")
    }
}

impl std::error::Error for NoRoom {}

/// Makes a [`Rank`] for a [`Placement`] in the one order space of the byte-compared rank text.
pub trait RankScheme {
    /// A rank that sorts where `placement` says: `First` below every rank the scheme made before, `After(a)` above `a` and below
    /// everything above `a`, `Before(b)` the mirror, `Between(a, b)` strictly between (`a` below `b`).
    ///
    /// # Errors
    /// [`NoRoom`] when no such rank exists or can be made; it never panics.
    fn place(&self, placement: &Placement) -> Result<Rank, NoRoom>;
}
