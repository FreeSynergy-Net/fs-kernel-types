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
    /// E: ranks of two schemes do not sort correctly next to each other.
    CrossSchemeOrder,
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

/// Places `at` in `list` (kept sorted, bytes) with `scheme`; `None` when the scheme refuses (the run then goes on).
fn insert(
    scheme: &dyn RankScheme,
    list: &mut Vec<Rank>,
    generator: &mut Lcg,
    broken: &mut Vec<RankRow>,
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
        insert(scheme, &mut list, &mut generator, &mut broken);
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
        insert(scheme, &mut list, &mut generator, &mut broken);
    }
    let mut cross = Vec::new();
    if !broken.is_empty() || list.windows(2).any(|pair| pair[0] >= pair[1]) {
        cross.push(RankRow::CrossSchemeOrder);
    }
    cross
}

#[cfg(test)]
mod tests {
    use super::{RankRow, rank_scheme_kit, rank_schemes_cross_kit};
    use crate::{NoRoom, Placement, Rank, RankScheme};

    /// A test-only scheme: ranks are decimal fractions `0.d1d2…` written as the digits, no trailing `0`; the midpoint is exact.
    struct Decimal;

    fn digits(rank: &Rank) -> Option<Vec<u8>> {
        let text = rank.as_text();
        text.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then(|| text.bytes().map(|byte| byte - b'0').collect())
    }

    /// `(a + b) / 2` of two fractions given as digit rows (`a` below `b`), with the integer part `0` or `1` in front.
    fn midpoint(a: &[u8], b: &[u8]) -> Option<Rank> {
        let width = a.len().max(b.len()) + 1;
        let pad = |row: &[u8]| {
            let mut padded = row.to_vec();
            padded.resize(width, 0);
            padded
        };
        let (a, b) = (pad(a), pad(b));
        let mut sum = vec![0u8; width + 1];
        let mut carry = 0;
        for index in (0..width).rev() {
            let total = a[index] + b[index] + carry;
            sum[index + 1] = total % 10;
            carry = total / 10;
        }
        sum[0] = carry;
        let mut half = Vec::with_capacity(width + 1);
        let mut rest = 0;
        for digit in &sum {
            let value = rest * 10 + digit;
            half.push(value / 2);
            rest = value % 2;
        }
        if rest != 0 {
            half.push(5);
        }
        half.remove(0);
        while half.last() == Some(&0) {
            half.pop();
        }
        if half.is_empty() || half.len() > 200 {
            return None;
        }
        let text: String = half.iter().map(|digit| char::from(b'0' + digit)).collect();
        Rank::parse(&text).ok()
    }

    impl RankScheme for Decimal {
        fn place(&self, placement: &Placement) -> Result<Rank, NoRoom> {
            // The open ends of the order: below everything is 0.0, above everything is 0.99… (a floor of this test scheme).
            let top = [9u8; 40];
            let (low, high) = match placement {
                Placement::First => (vec![], vec![1]),
                Placement::After(rank) => (digits(rank).ok_or(NoRoom)?, top.to_vec()),
                Placement::Before(rank) => (vec![], digits(rank).ok_or(NoRoom)?),
                Placement::Between(a, b) => (digits(a).ok_or(NoRoom)?, digits(b).ok_or(NoRoom)?),
            };
            if low >= high {
                return Err(NoRoom);
            }
            midpoint(&low, &high).ok_or(NoRoom)
        }
    }

    /// Deliberately broken: `Between` answers the lower rank itself, `After` answers the same rank.
    struct Broken;

    impl RankScheme for Broken {
        fn place(&self, placement: &Placement) -> Result<Rank, NoRoom> {
            match placement {
                Placement::First => Rank::parse("5").map_err(|_| NoRoom),
                Placement::After(rank) | Placement::Before(rank) | Placement::Between(rank, _) => {
                    Ok(rank.clone())
                }
            }
        }
    }

    /// Deliberately broken: panics on a refused placement instead of answering `NoRoom`.
    struct Panics;

    impl RankScheme for Panics {
        fn place(&self, placement: &Placement) -> Result<Rank, NoRoom> {
            Decimal.place(placement).map_err(|_| panic!("no room"))
        }
    }

    #[test]
    fn a_sound_scheme_keeps_every_row() {
        assert_eq!(rank_scheme_kit(&Decimal), vec![]);
        assert_eq!(rank_schemes_cross_kit(&Decimal, &Decimal), vec![]);
    }

    #[test]
    fn a_broken_scheme_fails_the_rows() {
        let broken = rank_scheme_kit(&Broken);
        assert!(!broken.is_empty(), "the kit must go red on a broken scheme");
        assert!(
            broken.contains(&RankRow::NoRoomNotRefused)
                || broken.contains(&RankRow::BetweenNotBetween)
                || broken.contains(&RankRow::OrderBroken)
        );
        assert_eq!(
            rank_schemes_cross_kit(&Decimal, &Broken),
            vec![RankRow::CrossSchemeOrder]
        );
    }

    #[test]
    fn a_scheme_that_panics_is_caught_by_row_d() {
        assert!(rank_scheme_kit(&Panics).contains(&RankRow::NoRoomNotRefused));
    }
}
