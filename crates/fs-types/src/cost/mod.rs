//! `cost`: cost kinds as data, and the cost objects made through them (LN-5 a, cut lane object rev 6).
//!
//! Pattern: Registry of kinds as DATA + Value Object (parse once at the edge: a `Measure` becomes a [`Cost`] only through
//! [`CostKind::admit`]) + Strategy ([`SumRule`], a closed pair named by data). Deviation: a cost kind HAS a
//! [`Dimension`](crate::Dimension), it is not a kind of one (composition, not extension). `Dimension` is a data struct,
//! not a trait; the kind narrows the units it allows, hands `admit` to its dimension and adds the planning rules (steps of
//! entered values, factors, sum rule, sensitivity class, roles). No new trait on `Dimension`.
//!
//! The rules of a sensitivity class (share per board, minimum number of contributors) are NOT here: the class is only a
//! name, the door enforces it (LN-6). Calculating with rates and factors (LN-7) is not here either.

mod words;

mod convert_in_dimension;
mod cost_value;
mod entry_steps;
mod kind;
mod kind_name;
mod kinds;
mod problem;
mod role_ref;
mod row;
mod same_unit_only;
mod sensitivity_name;
mod shipped;
mod sum_rule;
mod sum_rule_name;

pub use convert_in_dimension::ConvertInDimension;
pub use cost_value::Cost;
pub use entry_steps::EntrySteps;
pub use kind::CostKind;
pub use kind_name::{COST_KIND_NAME_MAX, CostKindName};
pub use kinds::CostKinds;
pub use problem::CostProblem;
pub use role_ref::RoleRef;
pub use row::{CostKindRow, RowField};
pub use same_unit_only::SameUnitOnly;
pub use sensitivity_name::SensitivityName;
pub use shipped::{COST_KIND_ENTRIES, cost_dimensions, shipped_cost_kinds};
pub use sum_rule::SumRule;
pub use sum_rule_name::SumRuleName;
