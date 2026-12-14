//! `UcumTable`: the `UnitTable` over the UCUM crate `octofhir-ucum` (feature `ucum`, package UN-1b).
//!
//! Pattern: Adapter - the only place in the workspace that knows the foreign UCUM crate. Our value objects go in and out
//! ([`UcumCode`], [`UnitFactor`], [`DimensionName`], [`Exact`]); no type of the crate is in a public signature, so the crate
//! can be swapped without a change for any caller. No float: the crate keeps a factor as a decimal of up to 28 digits, and
//! that decimal is turned into an [`Exact`] without loss.
//!
//! What it refuses with [`QuantityProblem::BadFactor`] (the unit is in the table, but has no exact linear or logarithmic
//! factor): a factor of [`ROUNDED_DIGITS`] or more significant digits, which the crate has rounded (`[in_us]`, `[ft_us]`,
//! `[pi]`, `Gb`), a special unit that is neither a temperature point nor a base-10 level (`[degF]`, `[degRe]`, `[pH]`, `Np`,
//! `bit`, `%[slope]`, `hp_X`), and a unit whose property the table does not name once (`m2`, `/min`, `km/h`).

use octofhir_ucum::{
    Case, ErrorKind, EvalResult, Number, SpecialKind, UcumError, UnitExpr, evaluate, get_all_units,
    get_canonical_units, lookup_unit, parse_expression,
};

use super::{Exact, QuantityProblem, UnitFactor, UnitTable};
use crate::{CheckedName, DimensionName, TypeProblem, UcumCode, UnitRef};

/// The property of a unit without a name in the table (`1`, an annotation on its own): UCUM calls it a number.
const NUMBER: &str = "number";

/// From this many significant digits a factor of the crate counts as rounded, not exact. Evidence (probe over all 312 units
/// of the table of `octofhir-ucum` 0.9.4): every exact factor has at most 19 significant digits (`[acr_br]`), every rounded
/// one at least 27. The crate rounds to 28 digits but then strips trailing zeros, so a rounded factor (`[in_us]`, `[mil_us]`,
/// `[mi_us]`, `Gb`, `Oe`) can show 27; the limit sits in the wide gap, far below that. Replace by a per-unit exact flag if
/// upstream brings one (card in CHECKLIST.md). The threshold rests on the exact pin `octofhir-ucum =0.9.4`: on EVERY bump of
/// the crate, re-probe it (run the sweep over all units; the test `no_factor_of_the_table_sits_in_the_gap_the_digit_limit_stands_on`
/// turns red when a factor lands between 20 and 26 digits).
const ROUNDED_DIGITS: u32 = 20;

/// Pattern: Adapter - the UCUM table (revision of the crate), read through `octofhir-ucum`. A unit without state: the table
/// is compiled into the crate.
#[derive(Clone, Copy, Debug, Default)]
pub struct UcumTable;

impl UnitTable for UcumTable {
    fn parse(&self, code: &str) -> Result<UcumCode, QuantityProblem> {
        let code = UcumCode::parse(code)?;
        let expression = parse_expression(code.as_str()).map_err(|e| read_problem(&code, &e))?;
        evaluate(&expression).map_err(|e| read_problem(&code, &e))?;
        Ok(code)
    }

    fn factor(&self, code: &UcumCode) -> Result<UnitFactor, QuantityProblem> {
        let bad = || QuantityProblem::BadFactor(UnitRef::Ucum(code.clone()));
        let expression = parse_expression(code.as_str()).map_err(|e| read_problem(code, &e))?;
        let result = evaluate(&expression).map_err(|e| read_problem(code, &e))?;
        let (factor, offset) = match result.special {
            None => {
                let canonical =
                    get_canonical_units(code.as_str()).map_err(|e| read_problem(code, &e))?;
                (canonical.factor, canonical.offset)
            }
            Some(term) => match term.unit.special {
                SpecialKind::Lg | SpecialKind::LgTimes2 => (term.scale, Number::ZERO),
                SpecialKind::Celsius => {
                    let canonical =
                        get_canonical_units(code.as_str()).map_err(|e| read_problem(code, &e))?;
                    (canonical.factor, canonical.offset)
                }
                _ => return Err(bad()),
            },
        };
        let property = property_of(&expression, &result).ok_or_else(bad)?;
        let (factor, offset) = (
            exact(factor).ok_or_else(bad)?,
            exact(offset).ok_or_else(bad)?,
        );
        UnitFactor::new(property, factor, offset).map_err(|_| bad())
    }
}

/// What the crate says about a code that does not read or evaluate, as our problem.
fn read_problem(code: &UcumCode, error: &UcumError) -> QuantityProblem {
    if matches!(error.kind, ErrorKind::UnitNotFound { .. }) {
        QuantityProblem::UnknownUnit(code.clone())
    } else {
        QuantityProblem::BadUnit(TypeProblem::BadUnit)
    }
}

/// The crate's decimal as an exact number; `None` when the crate has rounded it.
fn exact(number: Number) -> Option<Exact> {
    let (digits, power) = number.to_integer_and_exponent();
    if digits.unsigned_abs().checked_ilog10().map_or(0, |n| n + 1) >= ROUNDED_DIGITS {
        return None;
    }
    Some(Exact::from_i128(digits).times_ten_pow(power))
}

/// The UCUM `property` of the unit: that of the atom of a simple unit (`kg` is of `g`), else the one property all units of
/// the same dimension share. `None` when the table names none or several (`m2` is area and more).
fn property_of(expression: &UnitExpr, result: &EvalResult) -> Option<DimensionName> {
    let named = match expression {
        UnitExpr::Annotation(_) | UnitExpr::Numeric(_) if result.is_scalar() => Some(NUMBER),
        UnitExpr::Annotated(inner, _) => return property_of(inner, result),
        UnitExpr::Symbol(symbol) => lookup_unit(symbol, Case::Sensitive)
            .map(|(_, unit)| unit.property)
            .filter(|property| !property.is_empty()),
        _ => None,
    };
    match named {
        Some(property) => name(property),
        None if result.is_scalar() => name(NUMBER),
        None => shared_property(result),
    }
}

/// The one property every plain unit of the result's dimension has.
fn shared_property(result: &EvalResult) -> Option<DimensionName> {
    let mut found: Option<&str> = None;
    for unit in get_all_units() {
        let same = unit.dim == result.dim
            && !unit.special.is_special()
            && same_atoms(unit.arbitrary, &result.arbitrary);
        if !same || unit.property.is_empty() {
            continue;
        }
        match found {
            Some(other) if other != unit.property => return None,
            _ => found = Some(unit.property),
        }
    }
    found.and_then(name)
}

/// Whether a unit of the table has exactly the arbitrary atoms (with exponents) of the result: two different arbitrary units
/// (`[CFU]`, `[IU]`) are not of the same property just because both have one atom. The crate sorts the atoms of a result;
/// those of a table unit are sorted here.
fn same_atoms(unit: &[(&str, i32)], result: &[(&str, i32)]) -> bool {
    let mut unit = unit.to_vec();
    unit.sort_unstable();
    unit == result
}

/// A UCUM property as the name of a dimension (`electric current` is `electric-current`).
fn name(property: &str) -> Option<DimensionName> {
    DimensionName::parse(&property.to_lowercase().replace(' ', "-")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> Number {
        Number::parse(text).unwrap()
    }

    #[test]
    fn a_factor_of_twenty_digits_is_rounded_and_nineteen_are_exact() {
        assert!(exact(number("1234567890123456789")).is_some());
        assert!(exact(number("12345678901234567891")).is_none());
        assert!(exact(number("0.0000000000000000012345")).is_some());
    }
}
