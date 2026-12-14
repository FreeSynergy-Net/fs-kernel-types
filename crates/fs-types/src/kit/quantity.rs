//! The conformance check of dimensions of quantities: what every dimension entry keeps, run by the test of each registry.
//!
//! Pattern: Specification - one check (rows K1 to K5 of the trait review of cut units), run over every dimension of a
//! [`Dimensions`] registry against the [`UnitTable`] it was loaded from. Nothing in it is a list of dimensions: the rows
//! read the entries they are given.

use std::cmp::Ordering;

use crate::{
    Decimal, Dimension, DimensionName, Dimensions, Exact, Measure, Quantity, QuantityProblem,
    ScaleName, UcumCode, UnitRef, UnitTable,
};

/// Which row is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QuantityRule {
    /// K1: an allowed unit has another UCUM property (dimension) than the entry.
    Property,
    /// K2: the scale does not do what its name promises with a sum (affine refuses point + point, logarithmic refuses
    /// every sum, linear adds).
    Scale,
    /// K3: a quantity is not equal to its own conversion into another allowed unit on the exact path.
    ExactCompare,
    /// K4: units with different annotations are summed or compared, or units with the same annotations are refused as
    /// different.
    Annotation,
    /// K5: a unit that the table knows reaches another exact base through the entry than through the table.
    SameBase,
}

/// Pattern: Value Object - one broken row.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QuantityFault {
    /// The row.
    pub rule: QuantityRule,
    /// The dimension whose entry broke it.
    pub dimension: DimensionName,
}

/// Runs the rows K1 to K5 over every dimension of `dimensions`; `table` is the unit table the entries were loaded from.
/// Empty answer = green.
#[must_use]
pub fn run(dimensions: &Dimensions, table: &dyn UnitTable) -> Vec<QuantityFault> {
    let mut faults = Vec::new();
    for dimension in dimensions.iter() {
        let mut fail = |rule| {
            faults.push(QuantityFault {
                rule,
                dimension: dimension.name().clone(),
            });
        };
        if !property_ok(dimension, table) {
            fail(QuantityRule::Property);
        }
        if !scale_ok(dimension) {
            fail(QuantityRule::Scale);
        }
        if !exact_compare_ok(dimension) {
            fail(QuantityRule::ExactCompare);
        }
        if !annotation_ok(dimension) {
            fail(QuantityRule::Annotation);
        }
        if !same_base_ok(dimension, table) {
            fail(QuantityRule::SameBase);
        }
    }
    faults
}

fn one(dimension: &Dimension, code: &UcumCode) -> Option<Quantity> {
    let measure = Measure::new(Decimal::from_i64(1), UnitRef::Ucum(code.clone()));
    dimension.admit(measure).ok()
}

/// K1. A unit the table does not know is a data unit (local, with its own factor) and is not asked.
fn property_ok(dimension: &Dimension, table: &dyn UnitTable) -> bool {
    dimension.units().all(|(code, _)| match table.factor(code) {
        Ok(factor) => factor.property() == dimension.name(),
        Err(QuantityProblem::UnknownUnit(_)) => true,
        Err(_) => false,
    })
}

/// K2.
fn scale_ok(dimension: &Dimension) -> bool {
    let Some((code, _)) = dimension.units().next() else {
        return true;
    };
    let Some(q) = one(dimension, code) else {
        return false;
    };
    let sum = q.sum(&q);
    match dimension.scale() {
        ScaleName::Affine => sum == Err(QuantityProblem::PointPlusPoint),
        ScaleName::Logarithmic => sum == Err(QuantityProblem::NotAdditive),
        ScaleName::Linear => sum.is_ok(),
    }
}

/// The unit pairs of an entry, first against every other.
fn pairs(dimension: &Dimension) -> Vec<(&UcumCode, &UcumCode)> {
    let codes: Vec<&UcumCode> = dimension.units().map(|(code, _)| code).collect();
    codes
        .first()
        .map(|first| codes.iter().skip(1).map(|other| (*first, *other)).collect())
        .unwrap_or_default()
}

/// K3. Only when the converted value is a `Decimal` without loss, so the equality is the one a person can read
/// (`500 g == 0.5 kg`).
fn exact_compare_ok(dimension: &Dimension) -> bool {
    pairs(dimension).into_iter().all(|(from, to)| {
        let Some(q) = one(dimension, from) else {
            return false;
        };
        let Ok(exact) = q.exact_in(to) else {
            // Only units of different annotations may refuse (K4 checks that they do).
            return !from.same_annotations(to);
        };
        let Ok(value) = exact.to_decimal(Decimal::MAX_SCALE, crate::Rounding::Down) else {
            return true;
        };
        if Exact::from_decimal(&value) != exact {
            return true;
        }
        let there = dimension.admit(Measure::new(value, UnitRef::Ucum(to.clone())));
        there.is_ok_and(|other| q.compare(&other) == Ok(Ordering::Equal))
    })
}

/// K4.
fn annotation_ok(dimension: &Dimension) -> bool {
    pairs(dimension).into_iter().all(|(a, b)| {
        let (Some(x), Some(y)) = (one(dimension, a), one(dimension, b)) else {
            return false;
        };
        let refused = |r: Option<QuantityProblem>| {
            matches!(r, Some(QuantityProblem::AnnotationMismatch { .. }))
        };
        let (cmp, sum) = (refused(x.compare(&y).err()), refused(x.sum(&y).err()));
        if a.same_annotations(b) {
            !cmp && !sum
        } else {
            cmp && sum
        }
    })
}

/// K5.
fn same_base_ok(dimension: &Dimension, table: &dyn UnitTable) -> bool {
    dimension.units().all(|(code, own)| {
        let Ok(theirs) = table.factor(code) else {
            return true;
        };
        let scale = dimension.scale().scale();
        let one = Decimal::from_i64(1);
        scale.to_base(&one, own) == scale.to_base(&one, &theirs)
    })
}
