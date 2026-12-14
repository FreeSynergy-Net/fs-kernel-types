//! `Measure` and `UnitRef`: number and unit; money is a currency unit.

use std::cmp::Ordering;

use fs_kernel_types::{Decimal, MathProblem, Measure, TypeProblem, UnitRef};

fn eur(s: &str) -> Measure {
    Measure::from_parts(s, "iso4217:EUR").unwrap()
}

#[test]
fn units_read_and_write_one_text() {
    for t in [
        "iso4217:EUR",
        "rec20:KGM",
        "rec20:C62",
        "https://example.org/units/service-hour",
    ] {
        assert_eq!(UnitRef::parse(t).unwrap().canonical(), t);
    }
    assert!(UnitRef::parse("iso4217:EUR").unwrap().is_currency());
    assert!(!UnitRef::parse("rec20:HUR").unwrap().is_currency());
}

#[test]
fn bad_units_are_refused() {
    for t in [
        "iso4217:eur",
        "iso4217:EURO",
        "iso4217:",
        "rec20:kg",
        "rec20:ABCD",
        "rec20:",
    ] {
        assert_eq!(UnitRef::parse(t), Err(TypeProblem::BadUnit), "{t}");
    }
    assert_eq!(UnitRef::parse(""), Err(TypeProblem::Empty));
    assert!(UnitRef::parse("not a unit").is_err());
    assert_eq!(TypeProblem::BadUnit.code(), "unit.bad");
}

#[test]
fn same_unit_adds_other_unit_is_refused() {
    assert_eq!(
        eur("10.00").checked_add(&eur("2.50")).unwrap().to_parts(),
        ("12.50".into(), "iso4217:EUR".into())
    );
    assert_eq!(
        eur("10.00")
            .checked_sub(&eur("2.50"))
            .unwrap()
            .value
            .to_string(),
        "7.50"
    );
    let hours = Measure::from_parts("2", "rec20:HUR").unwrap();
    assert_eq!(eur("1").checked_add(&hours), Err(MathProblem::UnitMismatch));
    assert_eq!(eur("1").compare(&hours), Err(MathProblem::UnitMismatch));
}

#[test]
fn scaling_and_order() {
    let two_tickets = eur("12.50").scaled(&Decimal::from_i64(2)).unwrap();
    assert_eq!(two_tickets.value.to_string(), "25.00");
    assert_eq!(eur("1").compare(&eur("1.00")), Ok(Ordering::Equal));
    assert_eq!(eur("1").compare(&eur("2")), Ok(Ordering::Less));
    assert!(two_tickets.is_money());
    assert!(!Measure::from_parts("2", "rec20:HUR").unwrap().is_money());
}

#[test]
fn parts_round_trip() {
    let m = Measure::from_parts("0.5", "rec20:KGM").unwrap();
    let (v, u) = m.to_parts();
    assert_eq!(Measure::from_parts(&v, &u), Ok(m));
}

#[test]
fn a_unit_cannot_be_built_around_the_check() {
    // The code types have no public constructor; the only way in is `currency()` / `ece()` / `parse()`.
    assert_eq!(UnitRef::currency("eur"), Err(TypeProblem::BadUnit));
    assert_eq!(UnitRef::ece("kg"), Err(TypeProblem::BadUnit));
    match UnitRef::currency("EUR").unwrap() {
        UnitRef::Currency(c) => assert_eq!(c.as_str(), "EUR"),
        _ => panic!("not a currency"),
    }
}
