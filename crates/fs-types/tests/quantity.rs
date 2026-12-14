//! `Quantity`, `Dimension`, `Scale`, `Exact`: exact compare, sum and convert (cut units T1 to T10, as far as UN-1 reaches).

mod quantity_support;

use std::cmp::Ordering;

use fs_types::{
    Decimal, DimensionName, Dimensions, Exact, MathProblem, Measure, QuantityProblem, Rounding,
    ScaleName, TypeProblem, UnitFactor, UnitRef,
};
use quantity_support::{code, dimension, exact, name, registry};

fn m(value: &str, unit: &str) -> Measure {
    Measure::from_parts(value, &format!("ucum:{unit}")).unwrap()
}

#[test]
fn dimension_name_is_lower_kebab() {
    let faults = fs_types::contract_name::check_name::<DimensionName>(
        &["mass", "thermal-difference", "length2"],
        &[
            ("Mass", TypeProblem::Character),
            ("2d", TypeProblem::Character),
            ("mass-", TypeProblem::Character),
            ("a--b", TypeProblem::Character),
            ("a b", TypeProblem::Character),
            (&"a".repeat(65), TypeProblem::TooLong),
        ],
    );
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn ucum_unit_text_round_trips_and_old_lists_stay() {
    for t in [
        "ucum:kg",
        "ucum:[lb_av]",
        "ucum:Cel",
        "ucum:{piece}",
        "iso4217:EUR",
        "rec20:KGM",
    ] {
        assert_eq!(UnitRef::parse(t).unwrap().canonical(), t);
    }
    assert!(matches!(
        UnitRef::parse("ucum:kg").unwrap(),
        UnitRef::Ucum(_)
    ));
    assert!(matches!(
        UnitRef::parse("rec20:KGM").unwrap(),
        UnitRef::Ece(_)
    ));
    assert_eq!(UnitRef::parse("ucum:"), Err(TypeProblem::Empty));
    assert_eq!(UnitRef::parse("ucum:k g"), Err(TypeProblem::BadUnit));
}

#[test]
fn t1_exact_compare_across_units() {
    let mass = dimension("mass", ScaleName::Linear);
    let g = mass.admit(m("500", "g")).unwrap();
    let kg = mass.admit(m("0.5", "kg")).unwrap();
    assert_eq!(g.compare(&kg), Ok(Ordering::Equal));
    assert_eq!(
        g.measure().to_parts(),
        ("500".to_owned(), "ucum:g".to_owned())
    );
    let lb = mass.admit(m("1", "[lb_av]")).unwrap();
    let grams = mass.admit(m("453.59237", "g")).unwrap();
    assert_eq!(lb.compare(&grams), Ok(Ordering::Equal));
    assert_eq!(g.compare(&lb), Ok(Ordering::Greater));
}

#[test]
fn t2_unit_of_another_dimension_is_refused() {
    let temperature = dimension("temperature", ScaleName::Affine);
    let problem = temperature.admit(m("1", "kg")).unwrap_err();
    assert_eq!(problem.code(), "quantity.wrong-dimension");
    assert!(matches!(problem, QuantityProblem::WrongDimension { .. }));
    let money = Measure::from_parts("1.00", "iso4217:EUR").unwrap();
    assert!(dimension("mass", ScaleName::Linear).admit(money).is_err());
    let (mass, number) = (
        dimension("mass", ScaleName::Linear),
        dimension("number", ScaleName::Linear),
    );
    let a = mass.admit(m("1", "g")).unwrap();
    let b = number.admit(m("1", "{piece}")).unwrap();
    assert!(matches!(
        a.compare(&b),
        Err(QuantityProblem::OtherDimension { .. })
    ));
}

#[test]
fn t3_affine_point_plus_point_refused_step_moves_the_point() {
    let t = dimension("temperature", ScaleName::Affine);
    let c20 = t.admit(m("20", "Cel")).unwrap();
    assert_eq!(c20.sum(&c20), Err(QuantityProblem::PointPlusPoint));
    let step = t.admit(m("5", "K")).unwrap();
    let moved = c20.moved_by(&step).unwrap();
    assert_eq!(moved.measure().to_parts().0, "25");
    assert_eq!(moved.measure().unit, UnitRef::ucum("Cel").unwrap());
    let zero = t.admit(m("0", "Cel")).unwrap();
    let kelvin = t.admit(m("273.15", "K")).unwrap();
    assert_eq!(zero.compare(&kelvin), Ok(Ordering::Equal));
    assert_eq!(zero.base(), exact("273.15"));
}

#[test]
fn logarithmic_values_order_and_convert_but_do_not_add() {
    let level = dimension("level", ScaleName::Logarithmic);
    let ten_db = level.admit(m("10", "dB")).unwrap();
    let one_b = level.admit(m("1", "B")).unwrap();
    assert_eq!(ten_db.compare(&one_b), Ok(Ordering::Equal));
    assert_eq!(ten_db.sum(&one_b), Err(QuantityProblem::NotAdditive));
}

#[test]
fn t4_annotations_are_different_things() {
    let number = dimension("number", ScaleName::Linear);
    let piece = number.admit(m("3", "{piece}")).unwrap();
    let carton = number.admit(m("2", "{carton}")).unwrap();
    assert!(matches!(
        piece.sum(&carton),
        Err(QuantityProblem::AnnotationMismatch { .. })
    ));
    assert!(matches!(
        piece.compare(&carton),
        Err(QuantityProblem::AnnotationMismatch { .. })
    ));
    assert_eq!(piece.sum(&piece).unwrap().measure().to_parts().0, "6");
}

#[test]
fn sum_is_in_the_unit_of_the_first_and_exact() {
    let mass = dimension("mass", ScaleName::Linear);
    let total = mass
        .admit(m("500", "g"))
        .unwrap()
        .sum(&mass.admit(m("0.5", "kg")).unwrap())
        .unwrap();
    assert_eq!(
        total.measure().to_parts(),
        ("1000".to_owned(), "ucum:g".to_owned())
    );
}

#[test]
fn t9_exact_path_round_trip_and_display_is_not_fed_back() {
    let mass = dimension("mass", ScaleName::Linear);
    let g = mass.admit(m("500", "g")).unwrap();
    let to_lb = code("[lb_av]");
    let exact_lb = g.exact_in(&to_lb).unwrap();
    // back on the exact path: lb factor * exact_lb == 500
    assert_eq!(exact_lb.times(&exact("453.59237")), exact("500"));
    // the displayed (rounded) value is a different quantity
    let shown = g.convert(&to_lb).unwrap();
    assert_eq!(shown.measure().to_parts().0, "1");
    assert_ne!(shown.compare(&g), Ok(Ordering::Equal));
    assert_eq!(g.measure().to_parts().0, "500");
}

#[test]
fn convert_keeps_places_and_uses_the_rounding_of_the_dimension() {
    let mass = dimension("mass", ScaleName::Linear);
    let kg = mass.admit(m("1.250", "kg")).unwrap();
    assert_eq!(
        kg.convert(&code("g")).unwrap().measure().to_parts().0,
        "1250.000"
    );
    assert!(kg.convert(&code("K")).is_err());
}

#[test]
fn t10_a_data_unit_and_a_ucum_unit_reach_the_same_base() {
    // A local unit "pound" with its own code, factor and the same property.
    let mass = fs_types::Dimension::new(
        name("mass"),
        ScaleName::Linear,
        Rounding::HalfEven,
        vec![
            (
                code("g"),
                UnitFactor::new(name("mass"), exact("1"), exact("0")).unwrap(),
            ),
            (
                code("[lb_av]"),
                UnitFactor::new(name("mass"), exact("453.59237"), exact("0")).unwrap(),
            ),
            (
                code("lb-local"),
                UnitFactor::new(name("mass"), exact("453.59237"), exact("0")).unwrap(),
            ),
        ],
    )
    .unwrap();
    let a = mass.admit(m("2", "[lb_av]")).unwrap();
    let b = mass.admit(m("2", "lb-local")).unwrap();
    assert_eq!(a.base(), b.base());
    assert_eq!(a.compare(&b), Ok(Ordering::Equal));
}

#[test]
fn a_dimension_entry_is_checked_when_loaded() {
    let wrong = UnitFactor::new(name("length"), exact("1"), exact("0")).unwrap();
    let linear =
        |units| fs_types::Dimension::new(name("mass"), ScaleName::Linear, Rounding::Down, units);
    assert!(matches!(
        linear(vec![(code("g"), wrong)]),
        Err(QuantityProblem::WrongDimension { .. })
    ));
    let offset = UnitFactor::new(name("mass"), exact("1"), exact("1")).unwrap();
    assert_eq!(
        linear(vec![(code("g"), offset)]),
        Err(QuantityProblem::BadFactor)
    );
    let g = || {
        (
            code("g"),
            UnitFactor::new(name("mass"), exact("1"), exact("0")).unwrap(),
        )
    };
    assert_eq!(linear(vec![g(), g()]), Err(QuantityProblem::Duplicate));
    assert_eq!(
        UnitFactor::new(name("mass"), exact("0"), exact("0")),
        Err(QuantityProblem::BadFactor)
    );
}

#[test]
fn the_registry_finds_by_name_and_refuses_a_second_entry() {
    let mut all: Dimensions = registry();
    assert!(all.get(&name("mass")).is_some());
    assert!(all.get(&name("length")).is_none());
    assert_eq!(
        all.insert(dimension("mass", ScaleName::Linear)),
        Err(QuantityProblem::Duplicate)
    );
}

#[test]
fn scale_words_round_trip_and_unknown_is_refused() {
    for s in [ScaleName::Linear, ScaleName::Affine, ScaleName::Logarithmic] {
        assert_eq!(ScaleName::parse(s.word()), Ok(s));
        assert_eq!(s.scale().name(), &s);
    }
    assert_eq!(ScaleName::parse("cubic"), Err(TypeProblem::NotInList));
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
fn t8_wire_form_of_a_ucum_measure_is_the_unchanged_pair() {
    let measure = Measure::from_parts("12.50", "ucum:kg").unwrap();
    assert_eq!(
        measure.to_parts(),
        ("12.50".to_owned(), "ucum:kg".to_owned())
    );
    let admitted = dimension("mass", ScaleName::Linear)
        .admit(measure.clone())
        .unwrap();
    assert_eq!(admitted.measure(), &measure);
}
