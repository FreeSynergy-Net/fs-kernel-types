//! `UcumCode`: the code of a unit in the Unified Code for Units of Measure.
//!
//! Pattern: Value Object - a UCUM code (case-sensitive form, `kg`, `[lb_av]`, `Cel`, `{piece}`), checked for its FORM once at
//! the edge. Whether the unit exists is the unit table's to say (`UnitTable::parse`, UN-1b); no copy of the UCUM list is
//! kept here. An annotation in braces is part of the code and decides equality of dimensionless units.

use crate::TypeProblem;

/// The longest UCUM code, in bytes.
pub const UCUM_CODE_MAX: usize = 128;

/// Pattern: Value Object - a UCUM code of 1 to [`UCUM_CODE_MAX`] visible ASCII characters (UCUM `c/s` form: no space, no
/// control character), kept exactly as written.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UcumCode {
    code: String,
}

impl UcumCode {
    /// Read the code as written.
    ///
    /// # Errors
    /// [`TypeProblem::Empty`], [`TypeProblem::TooLong`], [`TypeProblem::BadUnit`] (not visible ASCII, or a space).
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > UCUM_CODE_MAX {
            return Err(TypeProblem::TooLong);
        }
        if !text.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(TypeProblem::BadUnit);
        }
        Ok(Self {
            code: text.to_owned(),
        })
    }

    /// The code as text, for the outer edge only (wire, file, database column).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.code
    }

    /// Whether both codes carry the same annotations in braces (`{piece}` against `{carton}` are different things).
    #[must_use]
    pub fn same_annotations(&self, other: &Self) -> bool {
        annotations(&self.code).eq(annotations(&other.code))
    }
}

/// The `{...}` parts of a code, in order.
fn annotations(code: &str) -> impl Iterator<Item = &str> {
    code.split('{')
        .skip(1)
        .map(|rest| rest.split_once('}').map_or(rest, |(inside, _)| inside))
}

impl std::fmt::Display for UcumCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.code)
    }
}
