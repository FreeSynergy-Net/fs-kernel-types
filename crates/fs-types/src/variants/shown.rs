//! What a thing with variants answered.
//!
//! Pattern: Value Object – the variant and how it was chosen, so a fallback is never silent.

use crate::Language;

/// Pattern: Value Object – the fallback as a fact: wanted X, got Y.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fallback<A = Language> {
    wanted: A,
    used: A,
}

impl<A> Fallback<A> {
    /// What the viewer wanted most.
    #[must_use]
    pub fn wanted(&self) -> &A {
        &self.wanted
    }

    /// What was given instead.
    #[must_use]
    pub fn used(&self) -> &A {
        &self.used
    }
}

/// How a variant was chosen. A closed set, matched where the marker is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Used<A = Language> {
    /// The most wanted value, or a wider form of it (`de` for `de-AT`).
    Exact(A),
    /// Another value than the most wanted one.
    Fallback(Fallback<A>),
    /// A variant that says nothing on this axis (a proper name, a person's own writing).
    Untagged,
    /// There is no variant at all; the renderer shows the name, never blank.
    Missing,
}

/// Pattern: Value Object – what a thing answered: the value and HOW it was chosen. It has no value exactly when
/// [`Used::Missing`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown<V, A = Language> {
    value: Option<V>,
    used: Used<A>,
}

impl<V, A> Shown<V, A> {
    /// The wanted variant.
    #[must_use]
    pub fn exact(value: V, on: A) -> Self {
        Self {
            value: Some(value),
            used: Used::Exact(on),
        }
    }

    /// Another variant than the wanted one.
    #[must_use]
    pub fn fell_back(value: V, wanted: A, used: A) -> Self {
        Self {
            value: Some(value),
            used: Used::Fallback(Fallback { wanted, used }),
        }
    }

    /// The variant without a value on the axis.
    #[must_use]
    pub fn untagged(value: V) -> Self {
        Self {
            value: Some(value),
            used: Used::Untagged,
        }
    }

    /// Nothing there.
    #[must_use]
    pub fn missing() -> Self {
        Self {
            value: None,
            used: Used::Missing,
        }
    }

    /// The variant; `None` only when [`Used::Missing`].
    #[must_use]
    pub fn value(&self) -> Option<&V> {
        self.value.as_ref()
    }

    /// The variant, taken out.
    #[must_use]
    pub fn into_value(self) -> Option<V> {
        self.value
    }

    /// How it was chosen.
    #[must_use]
    pub fn used(&self) -> &Used<A> {
        &self.used
    }

    /// The fallback, when it was one.
    #[must_use]
    pub fn fallback(&self) -> Option<&Fallback<A>> {
        match &self.used {
            Used::Fallback(fallback) => Some(fallback),
            _ => None,
        }
    }

    /// The same answer about a value made from this one (formatting a pattern, copying a reference).
    #[must_use]
    pub fn map<W>(self, make: impl FnOnce(V) -> W) -> Shown<W, A> {
        Shown {
            value: self.value.map(make),
            used: self.used,
        }
    }
}
