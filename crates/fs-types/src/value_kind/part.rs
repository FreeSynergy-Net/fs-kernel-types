//! One part of a whole.
//!
//! Pattern: Value Object (the child entry of the Composite); a referred part is the Proxy of the reference names.

use super::{Count, ValueKindName};
use crate::{CheckedName, TypeProblem};

/// The longest name of a part, in bytes.
pub const PART_NAME_MAX: usize = 64;

/// Pattern: Value Object - the machine name of a part: lower camel case, `[a-z][A-Za-z0-9]*`, at most
/// [`PART_NAME_MAX`] bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartName {
    name: String,
}

impl CheckedName for PartName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        todo!("CV-1 body, after the trait review: {text}")
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for PartName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// Pattern: Value Object - where the value of a part lives. A closed set of two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Held {
    /// The value is stored in this record (address, name).
    Inline,
    /// This record holds the id of a record of the kind's owner (home is a `Location` of the place module).
    Referred,
}

/// Pattern: Value Object - one part of a whole: its name, its kind, how many, and where the value lives.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Part {
    /// The name, unique in its whole.
    pub name: PartName,
    /// The kind of each value.
    pub kind: ValueKindName,
    /// How many values.
    pub count: Count,
    /// Stored here or referred to.
    pub held: Held,
}

impl Part {
    /// A part.
    #[must_use]
    pub fn new(name: PartName, kind: ValueKindName, count: Count, held: Held) -> Self {
        Self {
            name,
            kind,
            count,
            held,
        }
    }
}
