//! Dimensions and kinds for the cost tests, built by hand (no unit table: the units and factors are written here).

#![allow(dead_code)] // each test file uses a part of this

use fs_kernel_types::{
    CheckedName, Decimal, Dimension, DimensionName, Exact, Measure, Quantity, Rounding, ScaleName,
    UnitFactor, UnitRef,
};

pub fn dim_name(text: &str) -> DimensionName {
    DimensionName::parse(text).unwrap()
}

pub fn unit(text: &str) -> UnitRef {
    UnitRef::parse(text).unwrap()
}

pub fn dec(text: &str) -> Decimal {
    Decimal::parse(text).unwrap()
}

pub fn measure(value: &str, unit_text: &str) -> Measure {
    Measure::new(dec(value), unit(unit_text))
}

fn factor(property: &str, to_base: &str) -> UnitFactor {
    UnitFactor::new(
        dim_name(property),
        Exact::from_decimal(&dec(to_base)),
        Exact::zero(),
    )
    .unwrap()
}

/// Time in seconds: `s`, `min`, `h`, `d`, `wk`.
pub fn time_dimension() -> Dimension {
    let units = [
        ("ucum:s", "1"),
        ("ucum:min", "60"),
        ("ucum:h", "3600"),
        ("ucum:d", "86400"),
        ("ucum:wk", "604800"),
    ];
    Dimension::new(
        dim_name("time"),
        ScaleName::Linear,
        Rounding::HalfEven,
        units
            .iter()
            .map(|(u, f)| (unit(u), factor("time", f)))
            .collect(),
    )
    .unwrap()
}

/// Money: EUR and USD, each its own base (the dimension never converts between them).
pub fn money_dimension() -> Dimension {
    Dimension::new(
        dim_name("currency"),
        ScaleName::Linear,
        Rounding::HalfEven,
        ["iso4217:EUR", "iso4217:USD"]
            .iter()
            .map(|u| (unit(u), factor("currency", "1")))
            .collect(),
    )
    .unwrap()
}

/// Points: the one unit `{point}` of the own dimension `point-count`.
pub fn points_dimension() -> Dimension {
    Dimension::new(
        dim_name("point-count"),
        ScaleName::Linear,
        Rounding::HalfEven,
        vec![(unit("ucum:{point}"), factor("point-count", "1"))],
    )
    .unwrap()
}

pub fn quantity(dimension: &Dimension, value: &str, unit_text: &str) -> Quantity {
    dimension.admit(measure(value, unit_text)).unwrap()
}
