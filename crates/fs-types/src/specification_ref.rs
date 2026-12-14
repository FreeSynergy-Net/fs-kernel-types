//! `SpecificationRef`: the typed reference to ONE resource specification.
//!
//! Pattern: Value object, parse at the edge - a [`Reference`] together with the kind of its target, proven once (when it is
//! read) to be a kind that extends `ResourceSpecification`. Nobody downstream asks again whether a reference names a
//! product, a group of products or some other specification: it does (trait review of TP-1, T5; never a bare `Reference`).

use crate::{KindName, PublishedKinds, Reference};

/// Why a reference is no specification reference. New codes are appended (`non_exhaustive`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpecificationProblem {
    /// The kind of the target is not published, so nobody can say what it extends.
    UnknownKind(KindName),
    /// The target is of a kind that does not extend `ResourceSpecification`.
    NotASpecification(KindName),
}

impl SpecificationProblem {
    /// The stable code, as a translation key suffix (`problem.<code>`).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownKind(_) => "specification.unknown-kind",
            Self::NotASpecification(_) => "specification.not-a-specification",
        }
    }
}

impl std::fmt::Display for SpecificationProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "problem.{}", self.code())
    }
}

impl std::error::Error for SpecificationProblem {}

/// Pattern: Value object - the reference to one specification (a product, a group of products ...) and its kind.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SpecificationRef {
    target: Reference,
    kind: KindName,
}

impl SpecificationRef {
    /// The reference `target`, whose object is of the kind `kind` (the edge read it from the target), checked against the
    /// kinds `published`: the kind is the base `ResourceSpecification` or extends it, through any number of parents.
    ///
    /// # Errors
    /// [`SpecificationProblem::UnknownKind`] (the kind is not published), [`SpecificationProblem::NotASpecification`].
    pub fn from_reference(
        target: Reference,
        kind: KindName,
        published: &dyn PublishedKinds,
    ) -> Result<Self, SpecificationProblem> {
        let base = KindName::resource_specification();
        let Some(description) = published.kind(&kind) else {
            return Err(SpecificationProblem::UnknownKind(kind));
        };
        let mut open = description.parents().to_vec();
        let mut seen = vec![kind.clone()];
        let mut found = kind == base;
        while !found {
            let Some(parent) = open.pop() else { break };
            if seen.contains(&parent) {
                continue;
            }
            found = parent == base;
            if let Some(above) = published.kind(&parent) {
                open.extend_from_slice(above.parents());
            }
            seen.push(parent);
        }
        if found {
            Ok(Self { target, kind })
        } else {
            Err(SpecificationProblem::NotASpecification(kind))
        }
    }

    /// The reference to the specification.
    #[must_use]
    pub fn target(&self) -> &Reference {
        &self.target
    }

    /// The kind of the specification (`Product`, `ProductGroup` ...).
    #[must_use]
    pub fn kind(&self) -> &KindName {
        &self.kind
    }
}
