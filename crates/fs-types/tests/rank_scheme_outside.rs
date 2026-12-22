//! A `RankScheme` written OUTSIDE the crate (this file is its own crate target and sees only the public API) can answer its typed
//! refusal and runs the conformance kit from the public path.
//!
//! Pattern: Strategy – a toy scheme behind the one trait, proven by the kit.
#![cfg(feature = "conformance")]

use fs_kernel_types::kit::rank_scheme::{RankRow, rank_scheme_kit, rank_schemes_cross_kit};
use fs_kernel_types::{NoRoom, Placement, Rank, RankScheme};

/// A toy scheme that makes no rank at all: it can only build the refusal.
struct AlwaysRefuses;

impl RankScheme for AlwaysRefuses {
    fn place(&self, _placement: &Placement) -> Result<Rank, NoRoom> {
        Err(NoRoom::new())
    }
}

#[test]
fn an_outside_scheme_answers_no_room_and_the_kit_sees_it() {
    assert_eq!(AlwaysRefuses.place(&Placement::First), Err(NoRoom::new()));
    assert!(rank_scheme_kit(&AlwaysRefuses).contains(&RankRow::RefusedWithRoom));
    assert_eq!(
        rank_schemes_cross_kit(&AlwaysRefuses, &AlwaysRefuses),
        vec![RankRow::CrossSchemeOrder]
    );
}
