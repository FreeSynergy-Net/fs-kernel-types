//! `field_states`: the three states of an inherited field (inherit, own, empty) and their resolution, once.
//!
//! Pattern: Prototype – an instance holds only its own part and is resolved over its template's resolved values; the
//! object holds no template reference and no owner, so nothing here can leak either.
//!
//! The parts: [`FieldState`] (what one field holds), [`FieldStates`] (the owner's form), [`Resolved`] (what readers get:
//! values only), [`TemplateRule`] (what a sort of instance decides), [`FieldStateProblem`].
//!
//! Privacy rules (each has a test): readers get [`Resolved`] and never a state; a name in neither set is Empty, so a field
//! added later is Empty and nothing like "inherit all" exists; resolution goes ONE level per call (the sort's store
//! recurses); a sensitive field is Empty when a template is adopted and when a template is deleted, unless it is kept.

mod detach;
mod problem;
mod resolved;
mod rule;
mod state;
mod states;

pub use problem::FieldStateProblem;
pub use resolved::Resolved;
pub use rule::{Sensitivity, StartState, TemplateRule};
pub use state::FieldState;
pub use states::FieldStates;
