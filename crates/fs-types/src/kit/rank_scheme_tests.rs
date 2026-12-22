//! The tests of the rank kit: a sound test scheme passes every row, deliberately broken ones go red (red first).
//!
//! Pattern: Specification – the kit is run against test schemes whose rows are known.

use super::rank_scheme::{RankRow, rank_scheme_kit, rank_schemes_cross_kit};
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

/// Deliberately broken: answers `NoRoom` to everything.
struct Refuses;

impl RankScheme for Refuses {
    fn place(&self, _placement: &Placement) -> Result<Rank, NoRoom> {
        Err(NoRoom)
    }
}

/// Deliberately broken: only places next to ranks it made itself (it refuses a foreign one by its marker, here: any rank
/// that is not made of the digit 5 only), so it breaks R1.
struct RefusesForeign;

impl RankScheme for RefusesForeign {
    fn place(&self, placement: &Placement) -> Result<Rank, NoRoom> {
        let own = |rank: &Rank| rank.as_text().bytes().all(|byte| byte == b'5');
        match placement {
            Placement::After(rank) | Placement::Before(rank) if !own(rank) => Err(NoRoom),
            Placement::Between(a, b) if !(own(a) && own(b)) => Err(NoRoom),
            _ => Decimal.place(placement),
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
fn a_scheme_that_refuses_everything_is_red() {
    assert!(rank_scheme_kit(&Refuses).contains(&RankRow::RefusedWithRoom));
}

#[test]
fn a_scheme_that_refuses_foreign_ranks_is_red_in_the_cross_row() {
    assert_eq!(
        rank_schemes_cross_kit(&Decimal, &RefusesForeign),
        vec![RankRow::CrossSchemeOrder]
    );
    assert_eq!(
        rank_schemes_cross_kit(&Refuses, &Decimal),
        vec![RankRow::CrossSchemeOrder]
    );
}

#[test]
fn a_scheme_that_panics_is_caught_by_row_d() {
    assert!(rank_scheme_kit(&Panics).contains(&RankRow::NoRoomNotRefused));
}
