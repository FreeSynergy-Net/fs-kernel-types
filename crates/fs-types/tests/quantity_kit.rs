//! The check of dimensions (rows K1 to K5): green on a good registry, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each registry).
#![cfg(feature = "conformance")]

mod quantity_support;

use fs_types::kit::quantity::{QuantityRule, run};
use fs_types::{
    Dimension, Dimensions, Exact, Rounding, ScaleName, UcumCode, UnitFactor, UnitTable,
};
use quantity_support::{MemoryTable, code, dimension, exact, name, registry};

fn rules(all: &Dimensions) -> Vec<QuantityRule> {
    run(all, &MemoryTable).into_iter().map(|f| f.rule).collect()
}

fn one(d: Dimension) -> Dimensions {
    let mut all = Dimensions::new();
    all.insert(d).unwrap();
    all
}

#[test]
fn a_good_registry_is_green() {
    assert_eq!(run(&registry(), &MemoryTable), vec![]);
}

#[test]
fn k1_a_unit_of_another_property_in_the_table_goes_red() {
    // The entry says mass, the table says the unit "kg" is of "length".
    struct Skewed;
    impl UnitTable for Skewed {
        fn parse(&self, text: &str) -> Result<UcumCode, fs_types::QuantityProblem> {
            MemoryTable.parse(text)
        }
        fn factor(&self, c: &UcumCode) -> Result<UnitFactor, fs_types::QuantityProblem> {
            let f = MemoryTable.factor(c)?;
            let property = if c.as_str() == "kg" {
                name("length")
            } else {
                f.property().clone()
            };
            UnitFactor::new(property, f.factor().clone(), f.offset().clone())
        }
    }
    let faults = run(&one(dimension("mass", ScaleName::Linear)), &Skewed);
    assert!(faults.iter().any(|f| f.rule == QuantityRule::Property));
}

// K2, K3 and K4 check the closed set of scales and the quantity code itself. A scale cannot be injected (the set is
// closed on purpose), so these rows cannot be made red from outside; they are green on every scale kind below and
// guard a later change of `Scale` or `Quantity`.
#[test]
fn k2_k3_k4_hold_on_every_scale_kind() {
    for (property, scale) in [
        ("mass", ScaleName::Linear),
        ("temperature", ScaleName::Affine),
        ("level", ScaleName::Logarithmic),
        ("number", ScaleName::Linear),
        ("temperature", ScaleName::Linear),
    ] {
        let allowed: Vec<UcumCode> = if property == "temperature" && scale == ScaleName::Linear {
            vec![code("K")]
        } else {
            dimension(property, scale)
                .units()
                .map(|(c, _)| c.clone())
                .collect()
        };
        let d = Dimension::from_table(
            name(property),
            scale,
            Rounding::Down,
            &allowed,
            &MemoryTable,
        )
        .unwrap();
        assert_eq!(run(&one(d), &MemoryTable), vec![], "{property} {scale}");
    }
}

#[test]
fn k5_an_entry_with_another_factor_than_the_table_goes_red() {
    let wrong = Dimension::new(
        name("mass"),
        ScaleName::Linear,
        Rounding::Down,
        vec![
            (
                code("g"),
                UnitFactor::new(name("mass"), exact("1"), Exact::zero()).unwrap(),
            ),
            (
                code("kg"),
                UnitFactor::new(name("mass"), exact("999"), Exact::zero()).unwrap(),
            ),
        ],
    )
    .unwrap();
    let rules = rules(&one(wrong));
    assert!(rules.contains(&QuantityRule::SameBase), "{rules:?}");
}

#[test]
fn a_data_unit_is_not_asked_of_the_table() {
    let with_local = Dimension::new(
        name("mass"),
        ScaleName::Linear,
        Rounding::Down,
        vec![
            (
                code("g"),
                UnitFactor::new(name("mass"), exact("1"), Exact::zero()).unwrap(),
            ),
            (
                code("sack"),
                UnitFactor::new(name("mass"), exact("50000"), Exact::zero()).unwrap(),
            ),
        ],
    )
    .unwrap();
    assert_eq!(run(&one(with_local), &MemoryTable), vec![]);
}
