//! The name of a value kind.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - a basic word of `types.capnp` or the name of a whole.
//! No second name for a kind of object: a whole's name IS a [`KindName`], narrowed to what a type description may be
//! called.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use crate::types_capnp::BasicType;
use crate::{CheckedName, KindName, TypeProblem};

/// The longest name of a value kind, in bytes.
pub const VALUE_KIND_NAME_MAX: usize = crate::KIND_NAME_MAX;

/// What the name names; decided once, when it is made.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Inner {
    Basic(BasicType),
    Whole(KindName),
}

/// Pattern: Value Object - the name of a value kind: a basic word (`email`, `place`) or a type name (`Person`,
/// `[A-Z][A-Za-z0-9]{0,63}`). `unknown` is never a name. No `Default`. Ordered and hashed by the written name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueKindName {
    inner: Inner,
}

impl ValueKindName {
    /// The name of the leaf kind of `kind`; `None` for [`BasicType::Unknown`].
    #[must_use]
    pub fn basic(kind: BasicType) -> Option<Self> {
        BasicType::ALL.contains(&kind).then_some(Self {
            inner: Inner::Basic(kind),
        })
    }

    /// The whole `InlineText` (one paragraph: text and marks), the kind of an `inlineText` field. Said here only.
    ///
    /// # Panics
    /// Never: the word has the form of a type name (tested).
    #[must_use]
    pub fn inline_text() -> Self {
        KindName::parse("InlineText")
            .and_then(|kind| Self::whole(&kind))
            .expect("a type name")
    }

    /// The name of the whole that is the kind of object `kind`.
    ///
    /// # Errors
    /// `Character`: `kind` does not start upper case or holds something else than ASCII letters and digits.
    pub fn whole(kind: &KindName) -> Result<Self, TypeProblem> {
        let text = kind.as_str();
        let upper = text.bytes().next().is_some_and(|b| b.is_ascii_uppercase());
        if !upper || !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(TypeProblem::Character);
        }
        Ok(Self {
            inner: Inner::Whole(kind.clone()),
        })
    }

    /// The basic type of a leaf; `None` for a whole.
    #[must_use]
    pub fn as_basic(&self) -> Option<BasicType> {
        match &self.inner {
            Inner::Basic(basic) => Some(*basic),
            Inner::Whole(_) => None,
        }
    }

    /// The kind of object of a whole (what a link routes by); `None` for a leaf.
    #[must_use]
    pub fn as_whole(&self) -> Option<&KindName> {
        match &self.inner {
            Inner::Basic(_) => None,
            Inner::Whole(kind) => Some(kind),
        }
    }
}

impl CheckedName for ValueKindName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > VALUE_KIND_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        match BasicType::from_word(text) {
            Some(basic) => Ok(Self {
                inner: Inner::Basic(basic),
            }),
            None => Self::whole(&KindName::parse(text)?),
        }
    }

    fn as_str(&self) -> &str {
        match &self.inner {
            Inner::Basic(basic) => basic.word(),
            Inner::Whole(kind) => kind.as_str(),
        }
    }
}

impl Hash for ValueKindName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl PartialOrd for ValueKindName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ValueKindName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl std::fmt::Display for ValueKindName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
