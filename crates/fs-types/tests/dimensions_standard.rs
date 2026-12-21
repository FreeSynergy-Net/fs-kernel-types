//! The shipped dimension registry: a measure field is checked against it.
//!
//! Pattern: Specification (rows: counted, mass, wrong unit, unknown dimension, plain text).
#![cfg(feature = "ucum")]

use fs_kernel_types::{
    BasicRules, BasicType, CheckedName, DimensionName, Dimensions, FieldDescription, UcumTable,
};

fn rules() -> BasicRules {
    BasicRules::standard().with_dimensions(Dimensions::standard(&UcumTable).unwrap())
}

fn field(dimension: &str) -> FieldDescription {
    FieldDescription::new("x", BasicType::Measure)
        .label("t.x")
        .dimension(DimensionName::parse(dimension).unwrap())
}

#[test]
fn the_shipped_data_loads_every_dimension() {
    let all = Dimensions::standard(&UcumTable).unwrap();
    let names: Vec<_> = all.iter().map(|d| d.name().as_str().to_owned()).collect();
    for want in ["length", "mass", "number", "temperature", "time", "volume"] {
        assert!(names.iter().any(|n| n == want), "{want} missing: {names:?}");
    }
}

#[test]
fn a_serving_count_is_a_number() {
    assert_eq!(
        field("number")
            .check_typed(&rules(), "4 ucum:{serving}")
            .unwrap(),
        "4 ucum:{serving}"
    );
}

#[test]
fn a_mass_is_no_number_and_a_mass_field_takes_grams() {
    assert!(field("number").check_typed(&rules(), "4 ucum:g").is_err());
    assert_eq!(
        field("mass").check_typed(&rules(), "250 ucum:g").unwrap(),
        "250 ucum:g"
    );
    assert!(field("mass").check_typed(&rules(), "250 ucum:m").is_err());
    assert_eq!(
        field("temperature")
            .check_typed(&rules(), "20 ucum:Cel")
            .unwrap(),
        "20 ucum:Cel"
    );
}

#[test]
fn an_unknown_dimension_and_plain_text_are_refused() {
    assert!(field("flux").check_typed(&rules(), "4 ucum:g").is_err());
    assert!(field("mass").check_typed(&rules(), "lots").is_err());
    assert!(field("mass").check_typed(&rules(), "250").is_err());
}

#[test]
fn unreadable_or_odd_data_is_refused() {
    assert!(Dimensions::from_toml("not toml [", &UcumTable).is_err());
    let bad =
        "[[dimension]]\nname=\"mass\"\nscale=\"linear\"\nrounding=\"sideways\"\nunits=[\"g\"]\n";
    assert!(Dimensions::from_toml(bad, &UcumTable).is_err());
    let other =
        "[[dimension]]\nname=\"mass\"\nscale=\"linear\"\nrounding=\"half-even\"\nunits=[\"m\"]\n";
    assert!(Dimensions::from_toml(other, &UcumTable).is_err());
}
