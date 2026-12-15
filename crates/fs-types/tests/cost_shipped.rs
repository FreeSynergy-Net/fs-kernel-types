//! Cost kinds (LN-5 a), part 6: the shipped rows `cost.time`, `cost.points`, `cost.money` and their dimensions.
//!
//! Pattern: Specification (the default set is data; a host replaces or extends it with rows of its own).

mod cost_support;
mod quantity_support;

use cost_support::{kind_name, measure, money_dimension, role};
use fs_kernel_types::{
    COST_KIND_ENTRIES, CostKindName, CostKindRow, CostKinds, CostProblem, Dimensions, SumRuleName,
    UcumCode, UnitFactor, UnitTable, cost_dimensions, shipped_cost_kinds,
};
use quantity_support::{exact, name};

/// A table that knows the five time units exactly (the real one is tested with feature `ucum`).
struct TimeTable;

impl UnitTable for TimeTable {
    fn parse(&self, text: &str) -> Result<UcumCode, fs_kernel_types::QuantityProblem> {
        let c = quantity_support::code(text);
        self.factor(&c).map(|_| c)
    }

    fn factor(&self, c: &UcumCode) -> Result<UnitFactor, fs_kernel_types::QuantityProblem> {
        let seconds = match c.as_str() {
            "s" => "1",
            "min" => "60",
            "h" => "3600",
            "d" => "86400",
            "wk" => "604800",
            _ => {
                return Err(fs_kernel_types::QuantityProblem::UnknownUnit(c.clone()));
            }
        };
        Ok(UnitFactor::new(name("time"), exact(seconds), exact("0")).unwrap())
    }
}

fn host_dimensions() -> Dimensions {
    let mut all = Dimensions::new();
    for d in cost_dimensions(&TimeTable).unwrap() {
        all.insert(d).unwrap();
    }
    all.insert(money_dimension()).unwrap();
    all
}

fn shipped() -> CostKinds {
    shipped_cost_kinds(&host_dimensions()).unwrap()
}

#[test]
fn the_three_shipped_kinds_load() {
    let names: Vec<String> = shipped().iter().map(|k| k.name().to_string()).collect();
    assert_eq!(names, ["cost.money", "cost.points", "cost.time"]);
    assert_eq!(COST_KIND_ENTRIES.len(), 3);
}

#[test]
fn time_is_exact_time_units_only_and_adds_across_them() {
    let all = shipped();
    let time = all.get(&CostKindName::time()).unwrap();
    let units: Vec<String> = time
        .units()
        .iter()
        .map(fs_kernel_types::UnitRef::canonical)
        .collect();
    assert_eq!(units, ["ucum:s", "ucum:min", "ucum:h", "ucum:d", "ucum:wk"]);
    assert_eq!(time.sum_rule(), SumRuleName::ConvertInDimension);
    assert_ne!(time, &time.clone().without_factors(), "factors are on");
    assert!(matches!(
        time.admit(
            measure("1", "ucum:h"),
            Some(role("https://example.org/role/dev"))
        ),
        Err(CostProblem::RoleNotAllowed(_))
    ));
    let hour = all
        .admit(&CostKindName::time(), measure("1", "ucum:h"), None)
        .unwrap();
    let half = all
        .admit(&CostKindName::time(), measure("30", "ucum:min"), None)
        .unwrap();
    let sum = time
        .sum_rule()
        .rule()
        .sum(hour.quantity(), half.quantity())
        .unwrap();
    assert_eq!(sum.measure(), &measure("1.5", "ucum:h"));
    // A month is not an exact number of seconds: it is not shipped.
    assert!(matches!(
        all.admit(&CostKindName::time(), measure("1", "ucum:mo"), None),
        Err(CostProblem::UnitNotAllowed { .. })
    ));
}

#[test]
fn points_have_their_own_dimension_unit_steps_and_roles() {
    let all = shipped();
    let points = all.get(&kind_name("cost.points")).unwrap();
    assert_eq!(points.dimension().name().to_string(), "point-count");
    assert!(
        points
            .admit(
                measure("8", "ucum:{point}"),
                Some(role("https://example.org/role/dev"))
            )
            .is_ok()
    );
    let admit = |v: &str, r| all.admit(&kind_name("cost.points"), measure(v, "ucum:{point}"), r);
    assert!(admit("8", Some(role("https://example.org/role/dev"))).is_ok());
    assert!(matches!(
        admit("4", None),
        Err(CostProblem::OffSteps { .. })
    ));
    // The unit is not the shared `{point}` of the dimension `number`: time refuses it.
    assert!(matches!(
        all.admit(&CostKindName::time(), measure("1", "ucum:{point}"), None),
        Err(CostProblem::UnitNotAllowed { .. })
    ));
}

#[test]
fn money_adds_only_equal_units_and_may_derive_from_time() {
    let all = shipped();
    let money = all.get(&kind_name("cost.money")).unwrap();
    assert_eq!(money.sum_rule(), SumRuleName::SameUnitOnly);
    assert_eq!(money.may_derive_from(), &[CostKindName::time()]);
    assert_ne!(money, &money.clone().without_factors(), "factors are on");
    assert_eq!(money.sensitivity().to_string(), "pay");
    let eur = all
        .admit(
            &kind_name("cost.money"),
            measure("100", "iso4217:EUR"),
            None,
        )
        .unwrap();
    let usd = all
        .admit(&kind_name("cost.money"), measure("1", "iso4217:USD"), None)
        .unwrap();
    assert!(
        money
            .sum_rule()
            .rule()
            .sum(eur.quantity(), usd.quantity())
            .is_err()
    );
    assert_eq!(
        money
            .sum_rule()
            .rule()
            .sum(eur.quantity(), eur.quantity())
            .unwrap()
            .measure(),
        &measure("200", "iso4217:EUR")
    );
}

#[test]
fn money_needs_a_currency_dimension_from_the_host() {
    let mut without = Dimensions::new();
    for d in cost_dimensions(&TimeTable).unwrap() {
        without.insert(d).unwrap();
    }
    let got = shipped_cost_kinds(&without);
    assert!(
        matches!(&got, Err(CostProblem::UnknownDimension(d)) if d.to_string() == "currency"),
        "{got:?}"
    );
}

#[test]
fn a_host_adds_a_kind_with_one_more_row_and_no_code() {
    let mut rows = COST_KIND_ENTRIES.to_vec();
    rows.push(CostKindRow {
        name: "cost.co2e",
        dimension: "time",
        units: &["ucum:h"],
        steps: &[],
        sum_rule: "convert-in-dimension",
        sensitivity: "normal",
        takes_factors: false,
        role_split: false,
        derive_from: &[],
    });
    let all = CostKinds::from_rows(&rows, &host_dimensions()).unwrap();
    assert_eq!(all.iter().count(), 4);
}

#[test]
fn every_shipped_unit_is_exact_in_its_dimension() {
    for kind in shipped().iter() {
        for unit in kind.units() {
            let factor = kind.dimension().factor(unit).unwrap();
            assert_eq!(factor.property(), kind.dimension().name(), "{unit:?}");
        }
    }
}

#[test]
fn a_table_without_a_time_unit_fails_loud() {
    struct Empty;
    impl UnitTable for Empty {
        fn parse(&self, text: &str) -> Result<UcumCode, fs_kernel_types::QuantityProblem> {
            Ok(quantity_support::code(text))
        }
        fn factor(&self, c: &UcumCode) -> Result<UnitFactor, fs_kernel_types::QuantityProblem> {
            Err(fs_kernel_types::QuantityProblem::UnknownUnit(c.clone()))
        }
    }
    assert!(matches!(
        cost_dimensions(&Empty),
        Err(CostProblem::Quantity(_))
    ));
}
