//! UN-2 K1: a value of a `measure` field is checked against the dimension the field declares.
//!
//! Pattern: Specification (kit rows 1-5 of `FieldDescription::check_typed`; each row is shown red against a mutant by hand).

#[path = "quantity_support/mod.rs"]
mod quantity_support;

use fs_kernel_types::{
    BasicRules, BasicType, CheckedName, DimensionName, FieldDescription, RecordProblem,
    TypeDescription,
};
use quantity_support::registry;
use std::collections::BTreeMap;

fn mass_field(dimension: &str) -> FieldDescription {
    FieldDescription::new("weight", BasicType::Measure)
        .label("t.weight")
        .dimension(DimensionName::parse(dimension).unwrap())
}

fn with_registry() -> BasicRules {
    BasicRules::standard().with_dimensions(registry())
}

#[test]
fn row1_a_currency_in_a_mass_field_is_refused() {
    let r = mass_field("mass").check_typed(&with_registry(), "12 iso4217:EUR");
    assert_eq!(r, Err(RecordProblem::WrongDimension));
}

#[test]
fn row2_a_unit_of_the_dimension_is_accepted() {
    let r = mass_field("mass").check_typed(&with_registry(), " 12  ucum:kg ");
    assert_eq!(r.unwrap(), "12 ucum:kg");
}

#[test]
fn row3_a_dimension_without_a_registry_is_refused_closed() {
    let r = mass_field("mass").check_typed(&BasicRules::standard(), "12 ucum:kg");
    assert_eq!(r, Err(RecordProblem::DimensionUnknown));
}

#[test]
fn row4_a_dimension_name_the_registry_lacks_is_refused() {
    let r = mass_field("length").check_typed(&with_registry(), "12 ucum:kg");
    assert_eq!(r, Err(RecordProblem::DimensionUnknown));
}

#[test]
fn row5_a_free_measure_field_accepts_any_parsed_unit() {
    let free = FieldDescription::new("x", BasicType::Measure).label("t.x");
    for rules in [BasicRules::standard(), with_registry()] {
        assert_eq!(
            free.check_typed(&rules, "12 iso4217:EUR").unwrap(),
            "12 iso4217:EUR"
        );
        assert!(free.check_typed(&rules, "12 ucum:kg").is_ok());
        assert!(free.check_typed(&rules, "12 kg").is_err(), "still parsed");
    }
}

#[test]
fn a_whole_record_and_the_field_check_say_the_same() {
    let t = TypeDescription::new("Thing", "p", "s", "thing").field(mass_field("mass"));
    let rules = with_registry();
    let record = BTreeMap::from([("weight".to_owned(), vec!["12 iso4217:EUR".to_owned()])]);
    let issues = t.check_record(&rules, &record);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].problem, RecordProblem::WrongDimension);
    assert_eq!(
        t.check_value(&rules, "weight", "12 iso4217:EUR"),
        Err(RecordProblem::WrongDimension)
    );
    assert!(t.check_value(&rules, "weight", "12 ucum:g").is_ok());
}
