//! The name of a value kind.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - a basic word of `types.capnp` or the name of a whole.
//! No second name for a kind of object: a whole's name IS a [`KindName`], narrowed to what a type description may be
//! called.

use crate::types_capnp::BasicType;
use crate::{CheckedName, KindName, TypeProblem};

/// The longest name of a value kind, in bytes.
pub const VALUE_KIND_NAME_MAX: usize = crate::KIND_NAME_MAX;

/// Pattern: Value Object - the name of a value kind: a basic word (`email`, `place`) or a type name (`Person`,
/// `[A-Z][A-Za-z0-9]{0,63}`). `unknown` is never a name. No `Default`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueKindName {
    name: String,
}

impl ValueKindName {
    /// The name of the leaf kind of `kind`; `None` for [`BasicType::Unknown`].
    #[must_use]
    pub fn basic(kind: BasicType) -> Option<Self> {
        todo!("CV-1 body, after the trait review: {kind:?}")
    }

    /// The name of the whole that is the kind of object `kind`.
    ///
    /// # Errors
    /// `Character`: `kind` does not start upper case or holds something else than ASCII letters and digits.
    pub fn whole(kind: &KindName) -> Result<Self, TypeProblem> {
        todo!("CV-1 body, after the trait review: {kind}")
    }

    /// The basic type of a leaf; `None` for a whole.
    #[must_use]
    pub fn as_basic(&self) -> Option<BasicType> {
        todo!("CV-1 body, after the trait review")
    }

    /// The kind of object of a whole (what a link routes by); `None` for a leaf.
    #[must_use]
    pub fn as_whole(&self) -> Option<KindName> {
        todo!("CV-1 body, after the trait review")
    }
}

impl CheckedName for ValueKindName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        todo!("CV-1 body, after the trait review: {text}")
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for ValueKindName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}
