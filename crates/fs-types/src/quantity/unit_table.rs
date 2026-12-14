//! `UnitTable`: the one door to the table of units.
//!
//! Pattern: Adapter - the only place that knows the foreign UCUM crate (UN-1b brings the implementation behind the
//! feature `ucum`); everything else in this crate sees only these two questions.

use super::{QuantityProblem, UnitFactor};
use crate::UcumCode;

/// Pattern: Adapter - the one door to the UCUM table: text in, object out; the code in, its exact factor out. No unit list
/// is kept in this crate. Its conformance check: `kit::quantity::run` (feature `conformance`).
pub trait UnitTable: Send + Sync {
    /// Read a UCUM code at the edge: the code if the table knows the unit.
    ///
    /// # Errors
    /// [`QuantityProblem::BadUnit`] (not the form of a code), [`QuantityProblem::UnknownUnit`].
    fn parse(&self, code: &str) -> Result<UcumCode, QuantityProblem>;

    /// The exact factor, offset and dimension (UCUM property) of a unit.
    ///
    /// # Errors
    /// [`QuantityProblem::UnknownUnit`].
    fn factor(&self, code: &UcumCode) -> Result<UnitFactor, QuantityProblem>;
}
