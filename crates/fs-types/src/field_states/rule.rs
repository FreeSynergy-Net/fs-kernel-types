//! `TemplateRule`: what each sort of instance decides about its template.
//!
//! Pattern: Strategy – each sort brings its own template rule (person: direct parent kind; permit: only narrow; product
//! member: its group; settings: layer below). Deviation: it answers `Result`, not `Ruling` (fs-types cannot depend on
//! fs-kernel-decision, which depends on it); callers adapt the answer to a `Ruling`.

use super::FieldStateProblem;
use crate::{KindName, PartName, PublishedKinds};

/// How a field starts when a template is adopted. A closed set of two, read only in [`TemplateRule::start`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartState {
    /// The template's value is shown.
    Inherit,
    /// Nothing is shown until the owner decides.
    Empty,
}

/// Whether a field is sensitive (a phone number, a birthday). Data of the sort, never decided in this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitivity {
    /// An ordinary field.
    Open,
    /// A field that is Empty when a template is adopted and when it is deleted, unless the owner keeps it.
    Sensitive,
}

/// The rule of one sort of instance. Holds the sort's policy as data; this crate holds none.
/// Right and security checks (same owner, who may write) stay in the door and the store, never here.
pub trait TemplateRule<V>: Send + Sync {
    /// May an instance of kind `child` take a template of kind `template`? (Person: the direct parent kind.)
    ///
    /// # Errors
    /// [`FieldStateProblem::TemplateRefused`] when not.
    fn admits_template(
        &self,
        child: &KindName,
        template: &KindName,
        kinds: &dyn PublishedKinds,
    ) -> Result<(), FieldStateProblem>;

    /// May the instance hold `own` for `field`, given the template's value? (Permit: refuse a wider one.) Checked on
    /// every write and again on every resolution.
    ///
    /// # Errors
    /// [`FieldStateProblem::WiderThanTemplate`] or [`FieldStateProblem::NotAdmitted`].
    fn admits_own(
        &self,
        field: &PartName,
        own: &V,
        template: Option<&V>,
    ) -> Result<(), FieldStateProblem>;

    /// Is the field sensitive?
    fn sensitivity(&self, field: &PartName) -> Sensitivity;

    /// How the field starts when a template is chosen. Default: a sensitive field starts Empty, any other Inherit.
    fn start(&self, field: &PartName) -> StartState {
        match self.sensitivity(field) {
            Sensitivity::Sensitive => StartState::Empty,
            Sensitivity::Open => StartState::Inherit,
        }
    }
}
