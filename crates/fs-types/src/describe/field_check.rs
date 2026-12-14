//! `FieldDescription::check_typed`: one typed value against the whole field, its dimension included.
//!
//! Pattern: Tell, don't ask – the field is told "check this text" and answers yes (canonical text) or the problem; the
//! rule of the basic type runs first, then, for a `measure` field that declares a dimension, the dimension entry of the
//! registry on the rules admits the unit (`Dimension::admit`). A field without a dimension keeps a free unit; a field
//! WITH one and no registry (or no entry of that name) is refused, never passed as free (fail closed).

use crate::types_capnp::BasicType;
use crate::{BasicRules, BasicValue, DimensionName, Measure};

use super::{FieldDescription, RecordProblem};

impl FieldDescription {
    /// Check one typed value of this field; the canonical text.
    ///
    /// # Errors
    /// The value's own problem; [`RecordProblem::DimensionUnknown`] when the field declares a dimension that `rules`
    /// does not hold; [`RecordProblem::WrongDimension`] when the unit is not one of that dimension.
    pub fn check_typed(&self, rules: &BasicRules, typed: &str) -> Result<String, RecordProblem> {
        let canonical = rules
            .check(self.basic, typed, &self.choices)
            .map_err(RecordProblem::Value)?;
        let Some(name) = self
            .dimension
            .as_ref()
            .filter(|_| self.basic == BasicType::Measure)
        else {
            return Ok(canonical);
        };
        admit_dimension(rules, name, &canonical).map(|()| canonical)
    }
}

/// The one place a canonical `measure` text meets the dimension its field or part declares (fail closed: no registry or no
/// entry of that name is [`RecordProblem::DimensionUnknown`]). `FieldDescription::check_typed` and `Part::check_typed` both end here.
///
/// # Errors
/// [`RecordProblem::DimensionUnknown`], [`RecordProblem::WrongDimension`], or the problem of the text as a `measure`.
pub(crate) fn admit_dimension(
    rules: &BasicRules,
    name: &DimensionName,
    canonical: &str,
) -> Result<(), RecordProblem> {
    let dimension = rules
        .dimensions()
        .and_then(|all| all.get(name))
        .ok_or(RecordProblem::DimensionUnknown)?;
    let measure = Measure::parse(canonical).map_err(RecordProblem::Value)?;
    dimension
        .admit(measure)
        .map(|_| ())
        .map_err(|_| RecordProblem::WrongDimension)
}
