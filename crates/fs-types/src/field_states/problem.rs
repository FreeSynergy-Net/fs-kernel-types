//! `FieldStateProblem`: why a field state cannot be set or restored.
//!
//! Pattern: Value Object – a code with the field it is about, for the programmer of the sort.

use crate::{KindName, PartName};

/// A refused change of a field state. A refused change leaves the object unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldStateProblem {
    /// Inherit asked, but there is no template.
    NoTemplate(PartName),
    /// Inherit asked, but the template holds no value for the field (the field is not in its kind, or it is Empty there).
    NotInTemplate(PartName),
    /// An own value wider than what the template allows (the permit rule: a permit only narrows).
    WiderThanTemplate(PartName),
    /// An own value the rule does not admit for this field.
    NotAdmitted(PartName),
    /// The sort refuses this template kind for this kind.
    TemplateRefused {
        /// The kind of the instance.
        child: KindName,
        /// The kind of the template.
        template: KindName,
    },
    /// Stored parts that name one field as own and as inherited.
    InBothStates(PartName),
}

impl std::fmt::Display for FieldStateProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoTemplate(n) => write!(f, "{n}: inherit asked, there is no template"),
            Self::NotInTemplate(n) => write!(f, "{n}: the template holds no value for it"),
            Self::WiderThanTemplate(n) => write!(f, "{n}: wider than the template allows"),
            Self::NotAdmitted(n) => write!(f, "{n}: the value is not admitted"),
            Self::TemplateRefused { child, template } => {
                write!(f, "{child} may not take {template} as its template")
            }
            Self::InBothStates(n) => write!(f, "{n}: stored as own and as inherited"),
        }
    }
}

impl std::error::Error for FieldStateProblem {}
