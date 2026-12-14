//! The places a converted or summed value keeps (review M1): the value is never cut below what it had.

mod quantity_support;

use std::cmp::Ordering;

use fs_kernel_types::{Decimal, Exact, MathProblem, Measure, QuantityProblem, Rounding, ScaleName};
use quantity_support::{dimension, exact, unit};

fn m(value: &str, unit: &str) -> Measure {
    Measure::from_parts(value, &format!("ucum:{unit}")).unwrap()
}

#[test]
fn m1_convert_and_sum_keep_the_value() {
    let mass = dimension("mass", ScaleName::Linear);
    let q = |v, u| mass.admit(m(v, u)).unwrap();
    let text = |x: &fs_kernel_types::Quantity| x.measure().to_parts().0;
    assert_eq!(text(&q("500", "g").convert(&unit("kg")).unwrap()), "0.5");
    assert_eq!(text(&q("1", "kg").sum(&q("400", "g")).unwrap()), "1.4");
    assert_eq!(text(&q("1", "kg").sum(&q("500", "g")).unwrap()), "1.5");
    // no terminating decimal: the significant digits of the entered value (3) are kept
    assert_eq!(
        text(&q("500", "g").convert(&unit("[lb_av]")).unwrap()),
        "1.10"
    );
    assert_eq!(
        text(&q("1.250", "kg").convert(&unit("g")).unwrap()),
        "1250.000"
    );
    // the larger scale of the two operands is the least that is kept
    assert_eq!(text(&q("1", "kg").sum(&q("0.25", "kg")).unwrap()), "1.25");
    // the exact value never changes: 0.5 kg is still 500 g
    assert_eq!(
        q("500", "g")
            .convert(&unit("kg"))
            .unwrap()
            .compare(&q("500", "g")),
        Ok(Ordering::Equal)
    );
}

#[test]
fn m1_a_result_that_does_not_fit_stays_an_overflow() {
    let mass = dimension("mass", ScaleName::Linear);
    let big = mass
        .admit(Measure::new(Decimal::new(i64::MAX, 0).unwrap(), unit("kg")))
        .unwrap();
    assert_eq!(
        big.convert(&unit("g")),
        Err(QuantityProblem::Math(MathProblem::Overflow))
    );
}

#[test]
fn exact_is_exact_and_rounds_only_when_told() {
    let third = Exact::ratio(1, 3).unwrap();
    assert_eq!(third.times(&Exact::ratio(3, 1).unwrap()), Exact::one());
    assert_eq!(third.plus(&third).plus(&third), Exact::one());
    assert_eq!(Exact::ratio(1, 0), Err(MathProblem::DivideByZero));
    assert_eq!(
        Exact::one().divided_by(&Exact::zero()),
        Err(MathProblem::DivideByZero)
    );
    let d = |e: &Exact, places, mode| e.to_decimal(places, mode).unwrap().to_string();
    assert_eq!(d(&third, 2, Rounding::HalfEven), "0.33");
    assert_eq!(d(&Exact::ratio(5, 2).unwrap(), 0, Rounding::HalfEven), "2");
    assert_eq!(d(&Exact::ratio(5, 2).unwrap(), 0, Rounding::HalfUp), "3");
    assert_eq!(d(&Exact::ratio(-5, 2).unwrap(), 0, Rounding::HalfUp), "-3");
    assert_eq!(d(&Exact::ratio(-5, 2).unwrap(), 0, Rounding::Floor), "-3");
    assert_eq!(d(&Exact::ratio(-5, 2).unwrap(), 0, Rounding::Ceiling), "-2");
    assert_eq!(d(&Exact::ratio(-7, 3).unwrap(), 0, Rounding::Down), "-2");
    assert_eq!(exact("4.5359237").times_ten_pow(-1), exact("0.45359237"));
    assert_eq!(exact("1.5").times_ten_pow(2), exact("150"));
    assert_eq!(
        third.to_decimal(19, Rounding::Down),
        Err(MathProblem::Scale)
    );
    let huge = Exact::from_decimal(&Decimal::new(i64::MAX, 0).unwrap()).times(&exact("10"));
    assert_eq!(
        huge.to_decimal(0, Rounding::Down),
        Err(MathProblem::Overflow)
    );
    assert_eq!(
        Exact::from_decimal(&Decimal::parse("12.50").unwrap()),
        Exact::ratio(25, 2).unwrap()
    );
}

#[test]
fn m5_a_sum_that_does_not_terminate_keeps_every_summand() {
    let mass = dimension("mass", ScaleName::Linear);
    let q = |v, u| mass.admit(m(v, u)).unwrap();
    let text = |x: &fs_kernel_types::Quantity| x.measure().to_parts().0;
    // 1 g is 0.0022046... lb: the gram must show
    assert_eq!(text(&q("1", "[lb_av]").sum(&q("1", "g")).unwrap()), "1.002");
    assert_eq!(
        text(&q("500", "g").convert(&unit("[lb_av]")).unwrap()),
        "1.10"
    );
}
