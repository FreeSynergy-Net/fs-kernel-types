//! `Decimal`: text form, exact arithmetic, explicit rounding, no wrap-around.

use fs_kernel_types::{Decimal, MathProblem, Rounding, TypeProblem};

fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}

#[test]
fn text_keeps_the_scale_as_written() {
    assert_eq!(d("12.50").to_string(), "12.50");
    assert_eq!(d("12.50").mantissa(), 1250);
    assert_eq!(d("12.50").scale(), 2);
    assert_eq!(d("-0.05").to_string(), "-0.05");
    assert_eq!(d("+7").to_string(), "7");
    assert_eq!(d("12.50").normalized().to_string(), "12.5");
}

#[test]
fn bad_text_is_refused_with_a_code() {
    for t in [
        "1e3", "1,5", ".", "-.", "--1", "1 2", "abc", "0x10", "1.2.3",
    ] {
        assert_eq!(Decimal::parse(t), Err(TypeProblem::BadDecimal), "{t}");
    }
    assert_eq!(Decimal::parse("  "), Err(TypeProblem::Empty));
    assert_eq!(
        Decimal::parse("9223372036854775808"),
        Err(TypeProblem::OutOfRange)
    );
    // 19 places: nothing is cut off silently.
    assert_eq!(
        Decimal::parse("0.1234567890123456789"),
        Err(TypeProblem::OutOfRange)
    );
    assert_eq!(TypeProblem::BadDecimal.code(), "decimal.bad");
}

#[test]
fn equal_numbers_are_equal_whatever_the_scale() {
    use std::collections::HashSet;
    assert_eq!(d("1.0"), d("1.00"));
    assert!(d("1.5") > d("1.49"));
    assert!(d("-2") < d("-1.999"));
    let set: HashSet<Decimal> = [d("1.0"), d("1.00"), d("1")].into_iter().collect();
    assert_eq!(set.len(), 1);
}

#[test]
fn add_sub_mul_are_exact() {
    assert_eq!(
        d("0.1").checked_add(&d("0.20")).unwrap().to_string(),
        "0.30"
    );
    assert_eq!(
        d("1").checked_sub(&d("0.001")).unwrap().to_string(),
        "0.999"
    );
    assert_eq!(
        d("1.5").checked_mul(&d("2.25")).unwrap().to_string(),
        "3.375"
    );
    assert_eq!(d("5").checked_neg().unwrap().to_string(), "-5");
}

#[test]
fn overflow_is_an_error_never_a_wrap() {
    let max = Decimal::from_i64(i64::MAX);
    assert_eq!(
        max.checked_add(&Decimal::from_i64(1)),
        Err(MathProblem::Overflow)
    );
    assert_eq!(
        Decimal::from_i64(i64::MIN).checked_sub(&Decimal::from_i64(1)),
        Err(MathProblem::Overflow)
    );
    assert_eq!(
        max.checked_mul(&Decimal::from_i64(2)),
        Err(MathProblem::Overflow)
    );
    assert_eq!(
        Decimal::from_i64(i64::MIN).checked_neg(),
        Err(MathProblem::Overflow)
    );
}

#[test]
fn scale_too_large_is_an_error_never_a_rounding() {
    assert_eq!(Decimal::new(1, 19), Err(MathProblem::Scale));
    let tiny = Decimal::new(1, 10).unwrap();
    assert_eq!(tiny.checked_mul(&tiny), Err(MathProblem::Scale));
}

#[test]
fn rounding_names_its_mode() {
    let cases = [
        ("2.5", Rounding::HalfEven, "2"),
        ("3.5", Rounding::HalfEven, "4"),
        ("2.5", Rounding::HalfUp, "3"),
        ("-2.5", Rounding::HalfUp, "-3"),
        ("2.1", Rounding::Up, "3"),
        ("-2.1", Rounding::Up, "-3"),
        ("2.9", Rounding::Down, "2"),
        ("-2.9", Rounding::Down, "-2"),
        ("-2.1", Rounding::Floor, "-3"),
        ("2.1", Rounding::Floor, "2"),
        ("2.1", Rounding::Ceiling, "3"),
        ("-2.1", Rounding::Ceiling, "-2"),
        ("2.4", Rounding::HalfUp, "2"),
    ];
    for (n, mode, want) in cases {
        assert_eq!(
            d(n).round(0, mode).unwrap().to_string(),
            want,
            "{n} {mode:?}"
        );
    }
    assert_eq!(
        d("1.005").round(2, Rounding::HalfUp).unwrap().to_string(),
        "1.01"
    );
    assert_eq!(
        d("1.005").round(2, Rounding::HalfEven).unwrap().to_string(),
        "1.00"
    );
    assert_eq!(
        d("1.5").round(3, Rounding::Down).unwrap().to_string(),
        "1.500"
    );
}

#[test]
fn division_is_cut_to_the_places_asked_for() {
    assert_eq!(
        d("10")
            .div(&d("3"), 2, Rounding::HalfUp)
            .unwrap()
            .to_string(),
        "3.33"
    );
    assert_eq!(
        d("20")
            .div(&d("3"), 2, Rounding::HalfUp)
            .unwrap()
            .to_string(),
        "6.67"
    );
    assert_eq!(
        d("-10")
            .div(&d("4"), 0, Rounding::HalfEven)
            .unwrap()
            .to_string(),
        "-2"
    );
    assert_eq!(
        d("1.50")
            .div(&d("0.5"), 2, Rounding::Down)
            .unwrap()
            .to_string(),
        "3.00"
    );
    assert_eq!(
        d("1").div(&Decimal::ZERO, 2, Rounding::Down),
        Err(MathProblem::DivideByZero)
    );
    assert_eq!(
        d("1").div(&d("3"), 19, Rounding::Down),
        Err(MathProblem::Scale)
    );
}

#[test]
fn rust_decimal_is_the_bridge() {
    let x = d("12.50");
    assert_eq!(x.to_rust_decimal().to_string(), "12.50");
    assert_eq!(Decimal::try_from(x.to_rust_decimal()), Ok(x));
    let big = rust_decimal::Decimal::new(i64::MAX, 0) * rust_decimal::Decimal::new(10, 0);
    assert_eq!(Decimal::try_from(big), Err(MathProblem::Overflow));
    assert_eq!(MathProblem::Overflow.code(), "math.overflow");
}

#[test]
fn short_forms_of_xsd_decimal_are_read() {
    assert_eq!(d(".5").to_string(), "0.5");
    assert_eq!(d("-.25").to_string(), "-0.25");
    assert_eq!(d("5.").to_string(), "5");
    assert_eq!(d("007.50").to_string(), "7.50");
    assert_eq!(d("-0"), Decimal::ZERO);
    assert_eq!(d("-0.00").to_string(), "0.00");
}

#[test]
fn division_cuts_the_powers_of_ten_first() {
    let one = d("1.000000000000000000");
    assert_eq!(
        one.div(&one, 18, Rounding::Down).unwrap().to_string(),
        "1.000000000000000000"
    );
    assert_eq!(
        d("9.000000000000000000")
            .div(&d("3.000000000000000000"), 2, Rounding::Down)
            .unwrap()
            .to_string(),
        "3.00"
    );
    // A result that really does not fit is still an error.
    assert_eq!(
        Decimal::from_i64(i64::MAX).div(&d("0.000000000000000001"), 18, Rounding::Down),
        Err(MathProblem::Overflow)
    );
}

#[test]
fn half_even_and_negative_edges() {
    assert_eq!(
        d("-2.5").round(0, Rounding::HalfEven).unwrap().to_string(),
        "-2"
    );
    assert_eq!(
        d("-3.5").round(0, Rounding::HalfEven).unwrap().to_string(),
        "-4"
    );
    assert_eq!(d("-0.4").round(0, Rounding::HalfUp).unwrap(), Decimal::ZERO);
}
