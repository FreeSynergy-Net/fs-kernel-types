//! `FloorFact`, `FloorList` and `floor_digest`: the hard facts the kernel cannot start without.
//!
//! Pattern: Value Object - a fact is a name, a version and a digest; the list is sorted and unique.

use super::{Fingerprint, KernelName, same_name_folded};
use crate::TypeProblem;
use crate::contract_name::CheckedName;

/// The domain tag at the start of the encoding of [`floor_digest`].
const DOMAIN: &[u8] = b"fs-kernel-floor-v1";

/// Pattern: Value Object - one hard fact of the floor: name (`kernel.<name>`), version (`SemVer`) and the digest of what
/// the fact stands for. Const-constructible, so [`floor_facts!`](crate::floor_facts) can write it once as a const.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloorFact {
    /// The kernel name text.
    pub name: &'static str,
    /// The version text.
    pub version: &'static str,
    /// The digest bytes of the fact.
    pub digest: &'static [u8],
}

impl FloorFact {
    /// A fact; checked when it enters a [`FloorList`].
    #[must_use]
    pub const fn new(name: &'static str, version: &'static str, digest: &'static [u8]) -> Self {
        Self {
            name,
            version,
            digest,
        }
    }
}

/// Pattern: Value Object - the facts, sorted by name, names unique (compared case-folded), every fact checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloorList {
    facts: Vec<FloorFact>,
}

impl FloorList {
    /// The list of `facts`, in any order; it is sorted by name.
    ///
    /// # Errors
    /// `KernelBadName` (not a kernel name), `BadVersion` (not `SemVer`), `Empty` (no digest), `KernelFloorName` (two facts
    /// with the same name, case-folded).
    pub fn new(facts: &[FloorFact]) -> Result<Self, TypeProblem> {
        for fact in facts {
            KernelName::parse(fact.name)?;
            semver::Version::parse(fact.version).map_err(|_| TypeProblem::BadVersion)?;
            Fingerprint::new(fact.digest)?;
        }
        let mut sorted = facts.to_vec();
        sorted.sort_by(|a, b| a.name.cmp(b.name));
        if sorted
            .windows(2)
            .any(|w| same_name_folded(w[0].name, w[1].name))
        {
            return Err(TypeProblem::KernelFloorName);
        }
        Ok(Self { facts: sorted })
    }

    /// The facts, sorted by name.
    #[must_use]
    pub fn facts(&self) -> &[FloorFact] {
        &self.facts
    }

    /// True when `name` is the name of a floor fact (case-folded): signed data may never carry it.
    #[must_use]
    pub fn has_name(&self, name: &str) -> bool {
        self.facts.iter().any(|f| same_name_folded(f.name, name))
    }

    /// The digest over the whole list ([`floor_digest`]).
    #[must_use]
    pub fn digest(&self) -> Fingerprint {
        floor_digest(&self.facts)
    }
}

fn put(out: &mut Vec<u8>, part: &[u8]) {
    out.extend_from_slice(&(part.len() as u64).to_be_bytes());
    out.extend_from_slice(part);
}

/// The one digest function over a list of facts. Encoding (stable, `v1`): `put(DOMAIN)`, the count as 8 bytes big-endian,
/// then per fact, sorted by (name, version, digest) bytes, `put(name)`, `put(version)`, `put(digest)`; `put(x)` is the
/// length of `x` as 8 bytes big-endian followed by `x`, so no two different lists give the same bytes and the order of
/// `facts` does not matter. The result is this canonical encoding, NOT a hash: this crate holds no crypto. The signing
/// crate above hashes it with the release's hash function.
///
/// # Panics
/// Never: the encoding is never empty (it holds at least the domain tag), so the result is always a valid fingerprint.
#[must_use]
pub fn floor_digest(facts: &[FloorFact]) -> Fingerprint {
    let mut sorted = facts.to_vec();
    sorted.sort_by(|a, b| (a.name, a.version, a.digest).cmp(&(b.name, b.version, b.digest)));
    let mut out = Vec::new();
    put(&mut out, DOMAIN);
    out.extend_from_slice(&(sorted.len() as u64).to_be_bytes());
    for f in &sorted {
        put(&mut out, f.name.as_bytes());
        put(&mut out, f.version.as_bytes());
        put(&mut out, f.digest);
    }
    Fingerprint::new(&out).expect("the encoding holds the domain tag")
}
