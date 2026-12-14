//! The real UCUM table (`UcumTable`, package UN-1b) against the kit of dimensions and the facts the UCUM standard fixes.
//!
//! Pattern: Specification (the conformance check of `UnitTable`, run with the real table, not the in-memory one).
#![cfg(all(feature = "ucum", feature = "conformance"))]

mod quantity_support;

use fs_kernel_types::kit::quantity::{QuantityRule, run};
use fs_kernel_types::{
    Decimal, Dimension, Dimensions, Measure, QuantityProblem, Rounding, ScaleName, UcumCode,
    UcumTable, UnitFactor, UnitRef, UnitTable,
};
use quantity_support::{code, exact, name, unit};

fn factor(text: &str) -> UnitFactor {
    UcumTable.factor(&code(text)).unwrap()
}

fn dimension(property: &str, scale: ScaleName, units: &[&str]) -> Dimension {
    let allowed: Vec<UcumCode> = units.iter().map(|u| code(u)).collect();
    Dimension::from_table(
        name(property),
        scale,
        Rounding::HalfEven,
        &allowed,
        &UcumTable,
    )
    .unwrap()
}

fn one(d: Dimension) -> Dimensions {
    let mut all = Dimensions::new();
    all.insert(d).unwrap();
    all
}

#[test]
fn the_units_the_kit_facts_stand_on_exist_in_the_table() {
    // K3 passes silently when a unit is missing (it is K1's to say), so the units are proven here.
    for text in ["g", "kg", "[lb_av]"] {
        assert_eq!(UcumTable.parse(text).unwrap().as_str(), text);
    }
}

#[test]
fn k3_the_real_table_keeps_the_facts_of_the_standard() {
    assert_eq!(run(&Dimensions::new(), &UcumTable), vec![]);
    assert_eq!(factor("kg").factor(), &exact("1000"));
    assert_eq!(factor("[lb_av]").factor(), &exact("453.59237"));
    assert_eq!(factor("g").property(), &name("mass"));
}

#[test]
fn five_hundred_gram_are_half_a_kilogram_and_a_pound_is_exact() {
    let base = |value: &str, text: &str| exact(value).times(factor(text).factor());
    assert_eq!(base("500", "g"), base("0.5", "kg"));
    assert_eq!(base("1", "[lb_av]"), base("453.59237", "g"));
}

#[test]
fn k1_k5_a_good_entry_from_the_real_table_is_green() {
    let all = one(dimension(
        "mass",
        ScaleName::Linear,
        &["g", "kg", "[lb_av]"],
    ));
    assert_eq!(run(&all, &UcumTable), vec![]);
}

#[test]
fn a_mistyped_code_is_refused() {
    assert!(matches!(
        UcumTable.parse("[lb_avv]"),
        Err(QuantityProblem::UnknownUnit(_))
    ));
    assert!(matches!(
        UcumTable.parse("x y"),
        Err(QuantityProblem::BadUnit(_))
    ));
    let f = || UnitFactor::new(name("mass"), exact("1"), exact("0")).unwrap();
    let typo = Dimension::new(
        name("mass"),
        ScaleName::Linear,
        Rounding::Down,
        vec![(unit("g"), f()), (unit("[lb_avv]"), f())],
    )
    .unwrap();
    let rules: Vec<_> = run(&one(typo), &UcumTable)
        .into_iter()
        .map(|f| f.rule)
        .collect();
    assert!(rules.contains(&QuantityRule::Property), "{rules:?}");
}

#[test]
fn an_annotation_is_a_number_and_different_annotations_stay_different() {
    let pieces = dimension("number", ScaleName::Linear, &["{piece}", "{carton}", "1"]);
    assert_eq!(run(&one(pieces.clone()), &UcumTable), vec![]);
    let measure = |u: &str| Measure::new(Decimal::from_i64(2), unit(u));
    let (a, b) = (
        pieces.admit(measure("{piece}")).unwrap(),
        pieces.admit(measure("{carton}")).unwrap(),
    );
    assert!(matches!(
        a.compare(&b),
        Err(QuantityProblem::AnnotationMismatch { .. })
    ));
    assert_eq!(factor("{piece}").property(), &name("number"));
    assert_eq!(factor("{piece}").factor(), &exact("1"));
}

#[test]
fn temperature_points_have_an_exact_offset() {
    assert_eq!(factor("Cel").offset(), &exact("273.15"));
    assert_eq!(factor("K").offset(), &exact("0"));
    let all = one(dimension("temperature", ScaleName::Affine, &["K", "Cel"]));
    assert_eq!(run(&all, &UcumTable), vec![]);
}

#[test]
fn levels_are_in_the_log_domain_and_other_special_units_are_refused() {
    assert_eq!(factor("dB").factor(), &exact("0.1"));
    assert_eq!(factor("B").factor(), &exact("1"));
    assert_eq!(factor("dB").property(), &name("level"));
    // A factor the crate had to round (5/9), and functions that are no base-10 level.
    for text in ["[degF]", "[pH]", "Np"] {
        assert!(
            matches!(
                UcumTable.factor(&code(text)),
                Err(QuantityProblem::BadFactor(UnitRef::Ucum(_)))
            ),
            "{text}"
        );
    }
}

/// The significant digits of the crate's factor (its mantissa has no trailing zero).
fn digits(number: octofhir_ucum::Number) -> u32 {
    number
        .to_integer_and_exponent()
        .0
        .unsigned_abs()
        .checked_ilog10()
        .map_or(0, |n| n + 1)
}

#[test]
fn every_unit_of_the_table_is_accepted_with_an_exact_factor_or_refused_with_bad_factor() {
    // The gap the limit sits in: exact factors have at most 19 digits, rounded ones at least 27 (over all 312 units).
    let (mut accepted, mut refused) = (0, 0);
    for record in octofhir_ucum::get_all_units() {
        let text = record.code;
        let outcome = UcumTable.parse(text).and_then(|c| UcumTable.factor(&c));
        match outcome {
            Ok(_) => {
                accepted += 1;
                if let Ok(canonical) = octofhir_ucum::get_canonical_units(text) {
                    assert!(
                        digits(canonical.factor) < 20,
                        "{text} accepted with a rounded factor"
                    );
                    assert!(
                        digits(canonical.offset) < 20,
                        "{text} accepted with a rounded offset"
                    );
                }
            }
            Err(QuantityProblem::BadFactor(_)) => refused += 1,
            Err(other) => panic!("{text}: third outcome {other:?}"),
        }
    }
    assert!(
        accepted > 200 && refused > 10,
        "{accepted} accepted, {refused} refused"
    );
}

#[test]
fn units_whose_factor_the_crate_has_rounded_are_refused() {
    for text in [
        "[ft_us]", "[in_us]", "[mi_us]", "[mil_us]", "[pi]", "Gb", "Oe",
    ] {
        assert!(
            matches!(
                UcumTable.factor(&code(text)),
                Err(QuantityProblem::BadFactor(_))
            ),
            "{text}"
        );
    }
}

#[test]
fn compound_units_without_one_property_are_refused() {
    for text in ["m2", "/min", "mL/min", "km/h", "mmol/L"] {
        assert!(
            matches!(
                UcumTable.factor(&code(text)),
                Err(QuantityProblem::BadFactor(_))
            ),
            "{text}"
        );
    }
    assert_eq!(factor("N.m").property(), &name("energy"));
}

#[test]
fn no_factor_of_the_table_sits_in_the_gap_the_digit_limit_stands_on() {
    // The limit (20 digits) rests on a gap in `octofhir-ucum =0.9.4`: exact factors have at most 19 digits, rounded ones at
    // least 27. A crate bump that puts a factor between 20 and 26 digits turns this red: re-probe the limit then.
    const LIMIT: u32 = 20;
    const FIRST_ROUNDED: u32 = 27;
    const SKIPPED: usize = 18;
    let mut skipped = 0;
    for record in octofhir_ucum::get_all_units() {
        let Ok(canonical) = octofhir_ucum::get_canonical_units(record.code) else {
            skipped += 1;
            continue;
        };
        for (what, number) in [("factor", canonical.factor), ("offset", canonical.offset)] {
            let n = digits(number);
            assert!(
                !(LIMIT..FIRST_ROUNDED).contains(&n),
                "{} has a {what} of {n} digits, in the gap {LIMIT}..{FIRST_ROUNDED}: re-probe ROUNDED_DIGITS",
                record.code
            );
        }
    }
    // The sweep skips the units the crate cannot canonicalise; a bump that makes more of them fail would hollow it out.
    assert_eq!(
        skipped, SKIPPED,
        "the number of units the sweep skips changed"
    );
}

#[test]
fn two_different_arbitrary_units_are_not_of_the_same_property() {
    // `[CFU].1` is no symbol, so its property is the one all plain units with the same dimension AND the same arbitrary
    // atoms share: only `[CFU]`. Comparing the atoms by count (all arbitrary units have one) mixed in `[IU]` and the others.
    assert_eq!(
        factor("[CFU].1").property(),
        &name("amount-of-a-proliferating-organism")
    );
    assert_eq!(factor("[IU].1").property(), &name("arbitrary"));
}

#[test]
fn an_arbitrary_atom_with_another_exponent_never_gets_the_plain_units_property() {
    // `[CFU]` and `[IU]` exist as plain units; their reciprocal and square are of no table unit, so there is no property.
    for text in ["/[CFU]", "[IU]2"] {
        assert!(
            matches!(
                UcumTable.factor(&code(text)),
                Err(QuantityProblem::BadFactor(_))
            ),
            "{text}"
        );
    }
}
