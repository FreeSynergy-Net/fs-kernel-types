//! The type description a program reports for each data type it owns (ADR 0066 point 3).

mod allowed;
mod catalog_file;
mod check;
mod command;
mod describes;
mod edit;
mod edit_wire;
mod field;
mod problem;
mod record_commands;
mod record_edit;
mod registry;
mod type_description;
mod validate;
mod whole_edit;
mod whole_value;
mod whole_wire;
mod wire;

pub use crate::types_capnp::CommandKind;
pub use allowed::{AllowedMarks, Targets};
pub use check::{RecordIssue, RecordProblem};
pub use command::CommandDescription;
pub use describes::DescribesType;
pub use edit::{Edit, FieldEdit};
pub use field::FieldDescription;
pub use problem::DescriptionProblem;
pub use record_edit::RecordEdit;
pub use registry::TypeRegistry;
pub use type_description::TypeDescription;
pub(crate) use validate::label_key;
pub use whole_edit::{ChecksWhole, FieldChange, FieldPath, WholeChecks, WholeEdit};
pub use whole_value::{PartValue, Piece, WholeValue};
