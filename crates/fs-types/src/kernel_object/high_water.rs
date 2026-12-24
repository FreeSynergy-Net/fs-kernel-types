//! `HighWater` and `Rollback`: the rollback mark as a value.
//!
//! Pattern: Value Object - the host keeps it outside the store; this crate only judges two of them.

use std::collections::BTreeMap;

use semver::Version;

use super::{Fingerprint, KernelName};
use crate::TypeProblem;

/// Pattern: Value Object - the highest state ever accepted: the version of each kernel object and the digest of the whole
/// installed set. Storing it (owner-only, outside the store) is the host's job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighWater {
    /// The highest accepted version per kernel name.
    pub versions: BTreeMap<KernelName, Version>,
    /// The digest of the whole set at that state.
    pub set_digest: Fingerprint,
}

/// Why a state is below the mark. The code is `kernel-object.rollback` in every case.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rollback {
    /// A kernel object is at a lower version than the mark.
    Lower(KernelName),
    /// A kernel object the mark knows is gone: a lower set.
    Missing(KernelName),
    /// Same versions, another set digest: the set was changed under the mark.
    Changed,
}

impl Rollback {
    /// The problem word, always `kernel-object.rollback`.
    #[must_use]
    pub fn problem(&self) -> TypeProblem {
        TypeProblem::KernelRollback
    }
}

impl HighWater {
    /// Judges `now` against this mark: no version may go down, no kernel object may be gone, and a state with the same
    /// versions must have the same set digest. A higher version or an added kernel object is accepted.
    ///
    /// # Errors
    /// [`Rollback`]: the first break found, in name order.
    pub fn check(&self, now: &HighWater) -> Result<(), Rollback> {
        for (name, high) in &self.versions {
            match now.versions.get(name) {
                None => return Err(Rollback::Missing(name.clone())),
                Some(v) if v < high => return Err(Rollback::Lower(name.clone())),
                Some(_) => {}
            }
        }
        if self.versions == now.versions && self.set_digest != now.set_digest {
            return Err(Rollback::Changed);
        }
        Ok(())
    }
}
