//! `quantity`: a `Measure` proven to be of one dimension, with exact compare, sum and convert (cut units, package UN-1).
//!
//! Pattern: Value Object (parse once at the edge: `Measure` to `Quantity` through `Dimension::admit`) + Strategy (`Scale`:
//! linear, affine, logarithmic; a closed set of three) + Registry of dimensions as DATA. Deviation: the exact UCUM factors
//! come from a foreign crate behind the adapter trait `UnitTable` (UN-1b), not from a list in this crate.
//!
//! The stored and wire value stays the released `Decimal` of the `Measure`. Comparing, summing and converting go through
//! `Exact` (rational numbers, no float anywhere); a value is rounded only when it is stored or shown again, with the rule
//! of the dimension (data).

mod affine_scale;
mod difference;
mod dimension;
mod dimensions;
mod exact;
mod linear_scale;
mod logarithmic_scale;
mod places;
mod problem;
mod quantity_value;
mod scale;
mod scale_name;
mod standard;
#[cfg(feature = "ucum")]
mod ucum_table;
mod unit_factor;
mod unit_table;

pub use affine_scale::AffineScale;
pub use difference::Difference;
pub use dimension::{CURRENCY_DIMENSION, Dimension};
pub use dimensions::Dimensions;
pub use exact::Exact;
pub use linear_scale::LinearScale;
pub use logarithmic_scale::LogarithmicScale;
pub use problem::QuantityProblem;
pub use quantity_value::Quantity;
pub use scale::Scale;
pub use scale_name::ScaleName;
#[cfg(feature = "ucum")]
pub use ucum_table::UcumTable;
pub use unit_factor::UnitFactor;
pub use unit_table::UnitTable;
