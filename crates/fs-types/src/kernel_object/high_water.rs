//! `HighWater` and `Rollback`: the rollback mark as a value.
//!
//! Pattern: Value Object - the host keeps it outside the store; this crate only judges two of them.

use std::collections::BTreeMap;

use semver::Version;

use super::{ContentDigest, KernelName};
use crate::TypeProblem;

/// Pattern: Value Object - the highest state accepted of ONE kernel object: its version and the digest of its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighEntry {
    /// The highest accepted version.
    pub version: Version,
    /// The digest of the content at that version.
    pub digest: ContentDigest,
}

/// Pattern: Value Object - the highest state ever accepted: version and digest per kernel name, plus the digest of the
/// whole installed set as an extra check. Storing it (owner-only, outside the store) is the host's job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighWater {
    /// The highest accepted state per kernel name.
    pub entries: BTreeMap<KernelName, HighEntry>,
    /// The digest of the whole set at that state.
    pub set_digest: ContentDigest,
}

/// Why a state is below the mark. The problem word is `kernel-object.rollback` in every case.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rollback {
    /// A kernel object is at a lower version than the mark.
    Lower(KernelName),
    /// A kernel object the mark knows is gone: a lower set.
    Missing(KernelName),
    /// A kernel object has the same version as the mark but another digest: its content was swapped.
    Changed(KernelName),
    /// The same entries everywhere, another set digest: the set was changed under the mark.
    SetChanged,
}

impl Rollback {
    /// The problem word, always `kernel-object.rollback`.
    #[must_use]
    pub fn problem(&self) -> TypeProblem {
        TypeProblem::KernelRollback
    }
}

impl HighWater {
    /// Judges `now` against this mark, per name in name order: a missing entry, a lower version, and the same version
    /// with another digest are refused, whatever happens at the other entries. Only when every entry is identical and
    /// no entry was added is the set digest compared too. A higher version or an added entry is accepted.
    ///
    /// # Errors
    /// [`Rollback`]: the first break found.
    pub fn check(&self, now: &HighWater) -> Result<(), Rollback> {
        for (name, high) in &self.entries {
            let Some(current) = now.entries.get(name) else {
                return Err(Rollback::Missing(name.clone()));
            };
            if current.version < high.version {
                return Err(Rollback::Lower(name.clone()));
            }
            if current.version == high.version && current.digest != high.digest {
                return Err(Rollback::Changed(name.clone()));
            }
        }
        if self.entries == now.entries && self.set_digest != now.set_digest {
            return Err(Rollback::SetChanged);
        }
        Ok(())
    }
}
