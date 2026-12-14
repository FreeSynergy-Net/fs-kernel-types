//! A small in-memory unit table and dimension registry used by the quantity tests (the real table is UN-1b).

#![allow(dead_code)] // each test file uses a part of this

use fs_kernel_types::{
    CheckedName, Decimal, Dimension, DimensionName, Dimensions, Exact, QuantityProblem, Rounding,
    ScaleName, UcumCode, UnitFactor, UnitRef, UnitTable,
};

pub fn name(text: &str) -> DimensionName {
    DimensionName::parse(text).unwrap()
}

pub fn code(text: &str) -> UcumCode {
    UcumCode::parse(text).unwrap()
}

pub fn unit(text: &str) -> UnitRef {
    UnitRef::ucum(text).unwrap()
}

pub fn exact(text: &str) -> Exact {
    Exact::from_decimal(&Decimal::parse(text).unwrap())
}

/// (code, property, factor, offset)
const UNITS: &[(&str, &str, &str, &str)] = &[
    ("g", "mass", "1", "0"),
    ("kg", "mass", "1000", "0"),
    ("[lb_av]", "mass", "453.59237", "0"),
    ("K", "temperature", "1", "0"),
    ("Cel", "temperature", "1", "273.15"),
    ("{piece}", "number", "1", "0"),
    ("{carton}", "number", "1", "0"),
    ("B", "level", "1", "0"),
    ("dB", "level", "0.1", "0"),
];

pub struct MemoryTable;

impl UnitTable for MemoryTable {
    fn parse(&self, text: &str) -> Result<UcumCode, QuantityProblem> {
        let c = UcumCode::parse(text)?;
        self.factor(&c).map(|_| c)
    }

    fn factor(&self, c: &UcumCode) -> Result<UnitFactor, QuantityProblem> {
        let (_, property, factor, offset) = UNITS
            .iter()
            .find(|(unit, ..)| *unit == c.as_str())
            .ok_or_else(|| QuantityProblem::UnknownUnit(c.clone()))?;
        Ok(UnitFactor::new(name(property), exact(factor), exact(offset)).unwrap())
    }
}

pub fn dimension(property: &str, scale: ScaleName) -> Dimension {
    let allowed: Vec<UcumCode> = UNITS
        .iter()
        .filter(|(_, p, ..)| *p == property)
        .map(|(unit, ..)| code(unit))
        .collect();
    Dimension::from_table(
        name(property),
        scale,
        Rounding::HalfEven,
        &allowed,
        &MemoryTable,
    )
    .unwrap()
}

pub fn registry() -> Dimensions {
    let mut all = Dimensions::new();
    for (property, scale) in [
        ("mass", ScaleName::Linear),
        ("temperature", ScaleName::Affine),
        ("number", ScaleName::Linear),
        ("level", ScaleName::Logarithmic),
    ] {
        all.insert(dimension(property, scale)).unwrap();
    }
    all
}
