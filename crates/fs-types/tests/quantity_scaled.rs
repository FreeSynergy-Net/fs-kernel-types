//! `Quantity::scaled` (TP-1, review T7 and P3): the rows Q1 to Q3.
//!
//! Pattern: Specification (exact scaling keeps dimension, unit and exactness; a scale without a true zero is refused).

mod quantity_support;

use fs_kernel_types::{Decimal, Measure, QuantityProblem, ScaleName, UnitRef};
use quantity_support::{dimension, exact, registry, unit};

fn q(value: &str, unit_code: &str, property: &str) -> fs_kernel_types::Quantity {
    let all = registry();
    let measure = Measure::new(Decimal::parse(value).unwrap(), unit(unit_code));
    all.get(&quantity_support::name(property))
        .unwrap()
        .admit(measure)
        .unwrap()
}

/// Q1: `1.5 * 250 g` is `375 g`: exact, the same unit, the same dimension.
#[test]
fn q1_scaling_is_exact_and_keeps_unit_and_dimension() {
    let by = exact("1.5");
    let r = q("250", "g", "mass").scaled(&by).unwrap();
    assert_eq!(r.measure().value, Decimal::parse("375").unwrap());
    assert_eq!(r.measure().unit, unit("g"));
    assert_eq!(r.dimension(), &quantity_support::name("mass"));
    let kg = q("0.5", "kg", "mass").scaled(&by).unwrap();
    assert_eq!(kg.measure().value, Decimal::parse("0.75").unwrap());
    let pieces = q("12", "{piece}", "number")
        .scaled(&fs_kernel_types::Exact::ratio(1, 2).unwrap())
        .unwrap();
    assert_eq!(pieces.measure().value, Decimal::parse("6").unwrap());
    // the same value in two units stays the same value after scaling (exact, across units)
    let (a, b) = (q("500", "g", "mass"), q("0.5", "kg", "mass"));
    let (sa, sb) = (a.scaled(&by).unwrap(), b.scaled(&by).unwrap());
    assert_eq!(sa.compare(&sb), Ok(std::cmp::Ordering::Equal));
}

/// Q2: a quantity without a true zero is refused, with the dimension and the unit named.
#[test]
fn q2_a_scale_without_a_true_zero_is_refused() {
    let by = exact("1.5");
    let celsius = q("180", "Cel", "temperature").scaled(&by);
    assert!(
        matches!(&celsius, Err(QuantityProblem::NotScalable { unit: u, .. }) if *u == unit("Cel")),
        "{celsius:?}"
    );
    assert!(matches!(
        q("3", "dB", "level").scaled(&by),
        Err(QuantityProblem::NotScalable { .. })
    ));
    assert!(matches!(
        q("3", "K", "temperature").scaled(&by),
        Err(QuantityProblem::NotScalable { .. })
    ));
    assert_eq!(
        QuantityProblem::NotScalable {
            dimension: quantity_support::name("temperature"),
            unit: UnitRef::ucum("Cel").unwrap()
        }
        .code(),
        "quantity.not-scalable"
    );
}

/// Q3: the conformance row K7 is green over the registry (red proof: a hand mutant, see the CHANGELOG).
#[cfg(feature = "conformance")]
#[test]
fn q3_the_conformance_row_is_green() {
    use fs_kernel_types::kit::quantity::run;
    assert_eq!(run(&registry(), &quantity_support::MemoryTable), vec![]);
    assert_eq!(
        dimension("mass", ScaleName::Linear).scale(),
        ScaleName::Linear
    );
}
