//! `CommandDescription::rebound`: an inherited command works on the child.
//!
//! Pattern: Adapter – a command written for a parent is handed to the child with every reference to the parent turned
//! into a reference to the child (D8), in the input AND in the result (`standard_find` puts the target on the result).

use super::{CommandDescription, FieldDescription};
use crate::types_capnp::BasicType;
use crate::{CheckedName, KindName};

fn rebound_field(field: &FieldDescription, from: &KindName, to: &KindName) -> FieldDescription {
    let mut out = field.clone();
    if out.basic == BasicType::Reference && out.target == from.as_str() {
        to.as_str().clone_into(&mut out.target);
    }
    out
}

impl CommandDescription {
    /// This command with every `reference` to `from` pointing to `to` instead.
    #[must_use]
    pub(super) fn rebound(&self, from: &KindName, to: &KindName) -> Self {
        let mut out = self.clone();
        out.input = self
            .input
            .iter()
            .map(|f| rebound_field(f, from, to))
            .collect();
        out.result = self
            .result
            .iter()
            .map(|f| rebound_field(f, from, to))
            .collect();
        out
    }
}
