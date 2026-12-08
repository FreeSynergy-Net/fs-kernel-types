//! A local thing that changes a shared one.
//!
//! Pattern: Decorator ("extends") – the own variants win, everything else is the shared object's, by delegation.

use std::sync::Arc;

use super::{
    Axis, CommonSet, Coverage, Lookup, ObjectName, Reason, Ref, Required, Shown, Surroundings,
    Used, Variants,
};

/// Pattern: Decorator – a local object over a shared one. It cannot be built without a [`Reason`].
#[derive(Debug)]
pub struct Override<K: Variants> {
    base: Arc<K>,
    own: K,
    reason: Reason,
}

impl<K: Variants> Override<K> {
    /// `own` over the object `base` refers to in `set`.
    ///
    /// # Errors
    /// The set has no such object: the [`Lookup::Unknown`] answer, with the near names.
    pub fn new(
        base: &Ref<K>,
        set: &CommonSet<K>,
        own: K,
        reason: Reason,
    ) -> Result<Self, Lookup<K>> {
        match set.find(base.name()) {
            Lookup::Found(base) => Ok(Self { base, own, reason }),
            unknown @ Lookup::Unknown { .. } => Err(unknown),
        }
    }

    /// The shared object this one changes.
    #[must_use]
    pub fn base(&self) -> Ref<K> {
        Ref::new(self.base.name().clone())
    }

    /// Why it differs.
    #[must_use]
    pub fn reason(&self) -> &Reason {
        &self.reason
    }
}

/// How good an answer is for this viewer; smaller is better.
fn standing<V, A: Axis>(shown: &Shown<V, A>, around: &Surroundings) -> (u8, usize) {
    let rank = |a: &A| A::wanted(around).rank(a);
    match shown.used() {
        Used::Exact(on) => (0, rank(on).unwrap_or(0)),
        Used::Fallback(fallback) => rank(fallback.used()).map_or((2, 0), |place| (0, place)),
        Used::Untagged => (1, 0),
        Used::Missing => (3, 0),
    }
}

impl<K: Variants> Variants for Override<K> {
    type Value = K::Value;
    type On = K::On;

    fn name(&self) -> &ObjectName {
        self.own.name()
    }

    fn show(&self, around: &Surroundings) -> Shown<&K::Value, K::On> {
        let own = self.own.show(around);
        let shared = self.base.show(around);
        if standing(&shared, around) < standing(&own, around) {
            shared
        } else {
            own
        }
    }

    fn covers(&self, required: &Required<K::On>) -> Coverage<K::On> {
        let shared = self.base.covers(required);
        let own = self.own.covers(required);
        Coverage::lacking(
            own.missing()
                .iter()
                .filter(|a| shared.missing().contains(a))
                .cloned()
                .collect(),
        )
    }
}
