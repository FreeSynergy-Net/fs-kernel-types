//! Dimensions and kinds for the cost tests, built by hand (no unit table: the units and factors are written here).

#![allow(dead_code)] // each test file uses a part of this

use fs_kernel_types::{
    BasicValue, CheckedName, CostKind, CostKindName, Decimal, Dimension, DimensionName, Exact,
    Measure, Quantity, Reference, RoleRef, Rounding, ScaleName, SensitivityName, SumRuleName,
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

pub fn sensitivity(word: &str) -> SensitivityName {
    SensitivityName::parse(word).unwrap()
}

pub fn kind_name(word: &str) -> CostKindName {
    CostKindName::parse(word).unwrap()
}

/// Time, narrowed to hours and days (the dimension also holds s, min, wk).
pub fn time_kind() -> CostKind {
    CostKind::new(
        CostKindName::time(),
        time_dimension(),
        vec![unit("ucum:h"), unit("ucum:d")],
        SumRuleName::ConvertInDimension,
        sensitivity("normal"),
    )
    .unwrap()
}

/// Points on a Fibonacci scale, with roles.
pub fn points_kind() -> CostKind {
    CostKind::new(
        kind_name("cost.points"),
        points_dimension(),
        vec![unit("ucum:{point}")],
        SumRuleName::SameUnitOnly,
        sensitivity("normal"),
    )
    .unwrap()
    .with_scale(["1", "2", "3", "5", "8", "13"].map(dec).to_vec())
    .unwrap()
    .with_role_split()
}

pub fn role(iri: &str) -> RoleRef {
    RoleRef::new(Reference::parse(iri).unwrap())
}
