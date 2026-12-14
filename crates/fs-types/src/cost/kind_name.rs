//! The name of a cost kind.
//!
//! Pattern: Value Object - checked once, then read as written. A kind of cost is named by DATA (`cost.time`, `cost.co2e`); the
//! only name code knows is the one the user fixed: the time slot is always `cost.time`.

use super::words;
use crate::{CheckedName, TypeProblem};

/// The longest name of a cost kind, in bytes.
pub const COST_KIND_NAME_MAX: usize = words::NAME_MAX;

/// Pattern: Value Object - the name of a cost kind: dotted parts of lower-case ASCII letters, digits and `-`, the first a
/// letter, no empty part, no `-` at the edge of a part, no `--`, at most [`COST_KIND_NAME_MAX`] bytes. Case counts. No
/// `Default`: there is no empty kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CostKindName {
    name: String,
}

impl CheckedName for CostKindName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        words::check(text, true)?;
        Ok(Self {
            name: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl CostKindName {
    /// The one fixed name: the kind of the time slot of a task (the user's rule: "time is time"; not a policy).
    ///
    /// # Panics
    /// Never: the word is a valid cost kind name.
    #[must_use]
    pub fn time() -> Self {
        Self::parse("cost.time").expect("`cost.time` is a valid cost kind name")
    }
}

impl std::fmt::Display for CostKindName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
