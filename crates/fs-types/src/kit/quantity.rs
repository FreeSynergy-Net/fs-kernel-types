//! The conformance check of dimensions of quantities: what every dimension entry and every unit table keeps, run by the test
//! of each registry.
//!
//! Pattern: Specification - one check (rows K1, K3, K4 and K5 of the trait review of cut units; K2, the behaviour of a scale
//! on a sum, is covered by the tests of the three scales, because the set of scales is closed and no entry can break it),
//! run over every dimension of a [`Dimensions`] registry against the [`UnitTable`] it was loaded from. Nothing in it is a
//! list of dimensions: the rows read the entries they are given; K3 reads two facts the UCUM standard fixes.

use crate::{
    CURRENCY_DIMENSION, CheckedName, Decimal, Dimension, DimensionName, Dimensions, Exact, Measure,
    Quantity, QuantityProblem, ScaleName, UcumCode, UnitRef, UnitTable,
};

/// Which row is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QuantityRule {
    /// K1: a UCUM unit of an entry is unknown to the table, or has another UCUM property (dimension) than the entry.
    Property,
    /// K3: the table contradicts a fact the UCUM standard fixes (`500 g == 0.5 kg`, `1 [lb_av] == 453.59237 g`).
    UcumFacts,
    /// K4: units with different annotations are summed or compared, or units with the same annotations are refused as
    /// different (this checks this crate's rule over the given data).
    Annotation,
    /// K5: a UCUM unit reaches another exact base through the entry than through the table.
    SameBase,
    /// K6: two different units of the money dimension are compared, summed or converted instead of refused with `NoRate`.
    NoRate,
    /// K7: a quantity on a linear scale is not scaled exactly (`3 * q` has three times the base of `q`, in its own unit), or one
    /// on another scale is scaled instead of refused with `NotScalable`.
    Scaling,
}

/// Pattern: Value Object - one broken row.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct QuantityFault {
    /// The row.
    pub rule: QuantityRule,
    /// The dimension that broke it (for K3, the dimension the table names for the unit).
    pub dimension: DimensionName,
}

/// One side of a fact: a value and a UCUM code.
type Side = (&'static str, &'static str);

/// Facts the UCUM standard fixes: `(value, code)` equals `(value, code)`, both in the same dimension.
const FACTS: [(Side, Side); 2] = [
    (("500", "g"), ("0.5", "kg")),
    (("1", "[lb_av]"), ("453.59237", "g")),
];

/// Runs the rows over every dimension of `dimensions` and, once, over `table` itself (K3); `table` is the unit table the
/// entries were loaded from. Empty answer = green.
#[must_use]
pub fn run(dimensions: &Dimensions, table: &dyn UnitTable) -> Vec<QuantityFault> {
    let mut faults = ucum_facts(table);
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
        if !annotation_ok(dimension) {
            fail(QuantityRule::Annotation);
        }
        if !same_base_ok(dimension, table) {
            fail(QuantityRule::SameBase);
        }
        if !no_rate_ok(dimension) {
            fail(QuantityRule::NoRate);
        }
        if !scaling_ok(dimension) {
            fail(QuantityRule::Scaling);
        }
    }
    faults
}

fn ucum(code: &UnitRef) -> Option<&UcumCode> {
    match code {
        UnitRef::Ucum(code) => Some(code),
        _ => None,
    }
}

fn one(dimension: &Dimension, unit: &UnitRef) -> Option<Quantity> {
    let measure = Measure::new(Decimal::from_i64(1), unit.clone());
    dimension.admit(measure).ok()
}

/// K1. A unit of our own (an IRI) has no UCUM property and is not asked; a UCUM code the table does not know is red.
fn property_ok(dimension: &Dimension, table: &dyn UnitTable) -> bool {
    dimension
        .units()
        .filter_map(|(unit, _)| ucum(unit))
        .all(|code| {
            table
                .factor(code)
                .is_ok_and(|factor| factor.property() == dimension.name())
        })
}

/// K3. Both sides go through the table with the exact rule of a linear scale; a unit the table does not know is not a
/// fault of this row (K1 of the entries that use it says so).
fn ucum_facts(table: &dyn UnitTable) -> Vec<QuantityFault> {
    let base = |(value, code): Side| {
        let factor = table.factor(&UcumCode::parse(code).ok()?).ok()?;
        let value = Exact::from_decimal(&Decimal::parse(value).ok()?);
        Some((value.times(factor.factor()), factor.property().clone()))
    };
    FACTS
        .iter()
        .filter_map(|&(left, right)| {
            let ((a, property), (b, _)) = (base(left)?, base(right)?);
            (a != b).then_some(QuantityFault {
                rule: QuantityRule::UcumFacts,
                dimension: property,
            })
        })
        .collect()
}

/// The unit pairs of an entry, first against every other.
fn pairs(dimension: &Dimension) -> Vec<(&UnitRef, &UnitRef)> {
    let units: Vec<&UnitRef> = dimension.units().map(|(unit, _)| unit).collect();
    units
        .first()
        .map(|first| units.iter().skip(1).map(|other| (*first, *other)).collect())
        .unwrap_or_default()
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

/// K5. Units of our own are not in the table; a UCUM unit the table does not know is K1's to report.
fn same_base_ok(dimension: &Dimension, table: &dyn UnitTable) -> bool {
    dimension.units().all(|(unit, own)| {
        let Some(Ok(theirs)) = ucum(unit).map(|code| table.factor(code)) else {
            return true;
        };
        let scale = dimension.scale().scale();
        let one = Decimal::from_i64(1);
        scale.to_base(&one, own) == scale.to_base(&one, &theirs)
    })
}

/// K6. In the dimension of money no two different units (a currency or a unit of our own) have a rate in the entry:
/// compare, sum and convert of EVERY pair are refused with `NoRate`.
fn no_rate_ok(dimension: &Dimension) -> bool {
    if dimension.name().as_str() != CURRENCY_DIMENSION {
        return true;
    }
    let units: Vec<&UnitRef> = dimension.units().map(|(u, _)| u).collect();
    units.iter().all(|a| {
        units.iter().filter(|b| a != *b).all(|b| {
            let (Some(x), Some(y)) = (one(dimension, a), one(dimension, b)) else {
                return false;
            };
            let no_rate =
                |r: Option<QuantityProblem>| matches!(r, Some(QuantityProblem::NoRate { .. }));
            no_rate(x.compare(&y).err()) && no_rate(x.sum(&y).err()) && no_rate(x.convert(b).err())
        })
    })
}

/// K7. On a linear scale every unit scales exactly by three; on any other scale every unit is refused with `NotScalable`.
fn scaling_ok(dimension: &Dimension) -> bool {
    let by = Exact::from_i128(3);
    dimension.units().all(|(unit, _)| {
        let Some(q) = one(dimension, unit) else {
            return false;
        };
        match q.scaled(&by) {
            Ok(r) => {
                dimension.scale() == ScaleName::Linear
                    && r.base() == q.base().times(&by)
                    && r.measure().unit == *unit
                    && r.dimension() == q.dimension()
            }
            Err(problem) => {
                dimension.scale() != ScaleName::Linear
                    && matches!(problem, QuantityProblem::NotScalable { .. })
            }
        }
    })
}
