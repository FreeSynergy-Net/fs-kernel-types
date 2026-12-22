//! The conformance kit of [`RankScheme`]: what every scheme keeps, run by the test of each implementor (rows A to E of CUT-rank).
//!
//! Pattern: Specification – one check, run against every scheme; it answers the broken rows, an empty list means conformant.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::{Placement, Rank, RankScheme};

/// The rows of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RankRow {
    /// A: `Between(a, b)` does not sort strictly between `a` and `b`.
    BetweenNotBetween,
    /// B: `First`, `After` or `Before` broke the order against the run of placements.
    OrderBroken,
    /// C: the text of a rank does not read back to an equal rank.
    TextRoundTrip,
    /// D: a placement that has no room did not answer `NoRoom`, or the scheme panicked.
    NoRoomNotRefused,
    /// E: ranks of two schemes do not sort correctly next to each other, or a scheme refused a rank of the other one.
    CrossSchemeOrder,
    /// B: the scheme answered `NoRoom` where there is room (an empty list, or a place in a short run).
    RefusedWithRoom,
}

/// How many placements the long run of row B makes.
pub const RUN_LENGTH: usize = 400;

/// A tiny deterministic generator (a linear congruential one): the kit needs repeatable choices, not randomness.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap_or(0) % bound
    }
}

/// Places one rank in `list` (kept sorted, bytes) with `scheme`. A refusal is a broken row (`refused`): the lists of the kit are
/// short and the key space is far from used up, so there is always room.
fn insert(
    scheme: &dyn RankScheme,
    list: &mut Vec<Rank>,
    generator: &mut Lcg,
    broken: &mut Vec<RankRow>,
    refused: RankRow,
) {
    let count = list.len();
    let slot = generator.below(count + 1);
    let placement = if count == 0 {
        Placement::First
    } else if slot == 0 {
        Placement::Before(list[0].clone())
    } else if slot == count {
        Placement::After(list[count - 1].clone())
    } else {
        Placement::Between(list[slot - 1].clone(), list[slot].clone())
    };
    let Ok(made) = scheme.place(&placement) else {
        broken.push(refused);
        return;
    };
    let below_ok = slot == 0 || list[slot - 1] < made;
    let above_ok = slot == count || made < list[slot];
    if !(below_ok && above_ok) {
        broken.push(if matches!(placement, Placement::Between(..)) {
            RankRow::BetweenNotBetween
        } else {
            RankRow::OrderBroken
        });
        return;
    }
    list.insert(slot, made);
}

/// Rows A to D against one scheme. Empty = conformant.
#[must_use]
pub fn rank_scheme_kit(scheme: &dyn RankScheme) -> Vec<RankRow> {
    let mut broken = Vec::new();
    let mut list: Vec<Rank> = Vec::new();
    let mut generator = Lcg(7);
    for _ in 0..RUN_LENGTH {
        insert(
            scheme,
            &mut list,
            &mut generator,
            &mut broken,
            RankRow::RefusedWithRoom,
        );
    }
    if list.windows(2).any(|pair| pair[0] >= pair[1]) {
        broken.push(RankRow::OrderBroken);
    }
    if list
        .iter()
        .any(|rank| Rank::parse(rank.as_text()).as_ref() != Ok(rank))
    {
        broken.push(RankRow::TextRoundTrip);
    }
    if let [first, .., last] = list.as_slice() {
        let wrong_way = [
            Placement::Between(last.clone(), first.clone()),
            Placement::Between(first.clone(), first.clone()),
        ];
        for placement in &wrong_way {
            let answer = catch_unwind(AssertUnwindSafe(|| scheme.place(placement)));
            if !matches!(answer, Ok(Err(_))) {
                broken.push(RankRow::NoRoomNotRefused);
            }
        }
        // The key space runs out: keep asking for a rank right below the lowest; it may refuse, never panic.
        let mut lowest = first.clone();
        for _ in 0..(crate::rank::RANK_TEXT_MAX * 4) {
            let wish = Placement::Before(lowest.clone());
            match catch_unwind(AssertUnwindSafe(|| scheme.place(&wish))) {
                Err(_) => {
                    broken.push(RankRow::NoRoomNotRefused);
                    break;
                }
                Ok(Err(_)) => break,
                Ok(Ok(made)) => {
                    if made >= lowest {
                        broken.push(RankRow::OrderBroken);
                        break;
                    }
                    lowest = made;
                }
            }
        }
    }
    broken.dedup();
    broken
}

/// Row E: ranks of scheme `a` and of scheme `b` placed in ONE list sort correctly next to each other (the order is the value's).
/// Empty = conformant.
#[must_use]
pub fn rank_schemes_cross_kit(a: &dyn RankScheme, b: &dyn RankScheme) -> Vec<RankRow> {
    let mut list: Vec<Rank> = Vec::new();
    let mut broken = Vec::new();
    let mut generator = Lcg(11);
    for step in 0..RUN_LENGTH {
        let scheme = if step % 2 == 0 { a } else { b };
        insert(
            scheme,
            &mut list,
            &mut generator,
            &mut broken,
            RankRow::CrossSchemeOrder,
        );
    }
    let mut cross = Vec::new();
    if !broken.is_empty() || list.windows(2).any(|pair| pair[0] >= pair[1]) {
        cross.push(RankRow::CrossSchemeOrder);
    }
    cross
}
