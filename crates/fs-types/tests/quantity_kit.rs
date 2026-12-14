//! The check of dimensions (rows K1 to K5): green on a good registry, and able to go red.
//!
//! Pattern: Specification (the conformance check run by the test of each registry).
#![cfg(feature = "conformance")]

mod quantity_support;

use fs_kernel_types::kit::quantity::{QuantityRule, run};
use fs_kernel_types::{
    Dimension, Dimensions, Exact, Rounding, ScaleName, UcumCode, UnitFactor, UnitRef, UnitTable,
};
use quantity_support::{MemoryTable, dimension, exact, name, registry, unit};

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
        fn parse(&self, text: &str) -> Result<UcumCode, fs_kernel_types::QuantityProblem> {
            MemoryTable.parse(text)
        }
        fn factor(&self, c: &UcumCode) -> Result<UnitFactor, fs_kernel_types::QuantityProblem> {
            let f = MemoryTable.factor(c)?;
            let property = if c.as_str() == "kg" {
                name("length")
            } else {
                f.property().clone()
            };
            Ok(UnitFactor::new(property, f.factor().clone(), f.offset().clone()).unwrap())
        }
    }
    let faults = run(&one(dimension("mass", ScaleName::Linear)), &Skewed);
    assert!(faults.iter().any(|f| f.rule == QuantityRule::Property));
}

#[test]
fn k5_an_entry_with_another_factor_than_the_table_goes_red() {
    let wrong = Dimension::new(
        name("mass"),
        ScaleName::Linear,
        Rounding::Down,
        vec![
            (
                unit("g"),
                UnitFactor::new(name("mass"), exact("1"), Exact::zero()).unwrap(),
            ),
            (
                unit("kg"),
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
                unit("g"),
                UnitFactor::new(name("mass"), exact("1"), Exact::zero()).unwrap(),
            ),
            (
                UnitRef::parse("https://example.org/units/sack").unwrap(),
                UnitFactor::new(name("mass"), exact("50000"), Exact::zero()).unwrap(),
            ),
        ],
    )
    .unwrap();
    assert_eq!(run(&one(with_local), &MemoryTable), vec![]);
}

#[test]
fn k1_a_mistyped_ucum_code_in_an_entry_goes_red() {
    let f = || UnitFactor::new(name("mass"), exact("1"), Exact::zero()).unwrap();
    let typo = Dimension::new(
        name("mass"),
        ScaleName::Linear,
        Rounding::Down,
        vec![(unit("g"), f()), (unit("[lb_avv]"), f())],
    )
    .unwrap();
    let rules = rules(&one(typo));
    assert!(rules.contains(&QuantityRule::Property), "{rules:?}");
}

/// A table that answers like `MemoryTable` except for one unit.
struct Changed(&'static str, &'static str);

impl UnitTable for Changed {
    fn parse(&self, text: &str) -> Result<UcumCode, fs_kernel_types::QuantityProblem> {
        MemoryTable.parse(text)
    }
    fn factor(&self, c: &UcumCode) -> Result<UnitFactor, fs_kernel_types::QuantityProblem> {
        if c.as_str() == self.0 {
            return Ok(UnitFactor::new(name("mass"), exact(self.1), Exact::zero()).unwrap());
        }
        MemoryTable.factor(c)
    }
}

#[test]
fn k3_a_table_that_contradicts_the_ucum_standard_goes_red() {
    for table in [Changed("[lb_av]", "453.5924"), Changed("kg", "1001")] {
        let faults = run(&Dimensions::new(), &table);
        assert!(
            faults.iter().any(|f| f.rule == QuantityRule::UcumFacts),
            "{faults:?}"
        );
    }
    assert_eq!(run(&Dimensions::new(), &MemoryTable), vec![]);
}
