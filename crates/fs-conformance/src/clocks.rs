//! `StepClock`, `StepMonotonic`: clocks a test moves by hand, for every crate that takes a `Clock` or a `Monotonic`.
//!
//! Pattern: Fake (Test Double) - the real seams are in `fs-kernel-types`; these two live here so the published value crate keeps no
//! test double in its surface (advisors' ruling 22.12.2026). `FixedClock`, a real clock, stays in `fs-kernel-types`.

use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::Duration;

use fs_kernel_types::{Clock, Monotonic, Utc};

/// A wall clock a test steps forward or sets.
#[derive(Debug)]
pub struct StepClock(AtomicI64);

impl StepClock {
    /// A clock that says `at` until it is moved.
    #[must_use]
    pub fn at(at: Utc) -> Self {
        Self(AtomicI64::new(at.millis()))
    }

    /// Moves the clock forward by `by` (whole milliseconds).
    pub fn step(&self, by: Duration) {
        let by = i64::try_from(by.as_millis()).unwrap_or(i64::MAX);
        self.0.fetch_add(by, Ordering::SeqCst);
    }

    /// Sets the clock to `to`; a wall clock may jump back (that is the point of the type).
    pub fn set(&self, to: Utc) {
        self.0.store(to.millis(), Ordering::SeqCst);
    }
}

impl Clock for StepClock {
    fn now(&self) -> Utc {
        Utc::from_millis(self.0.load(Ordering::SeqCst))
    }
}

/// A monotonic clock a test steps forward; it has no way back.
#[derive(Debug, Default)]
pub struct StepMonotonic(AtomicU64);

impl StepMonotonic {
    /// A clock at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the clock forward by `by`.
    pub fn step(&self, by: Duration) {
        let by = u64::try_from(by.as_nanos()).unwrap_or(u64::MAX);
        self.0.fetch_add(by, Ordering::SeqCst);
    }
}

impl Monotonic for StepMonotonic {
    fn elapsed(&self) -> Duration {
        Duration::from_nanos(self.0.load(Ordering::SeqCst))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_clock_moves_by_hand_and_may_jump_back() {
        let clock = StepClock::at(Utc::from_millis(1_000));
        clock.step(Duration::from_secs(2));
        assert_eq!(clock.now(), Utc::from_millis(3_000));
        clock.set(Utc::from_millis(500));
        assert_eq!(clock.now(), Utc::from_millis(500));
    }

    #[test]
    fn a_step_monotonic_only_goes_forward() {
        let clock = StepMonotonic::new();
        let first = clock.elapsed();
        clock.step(Duration::from_millis(5));
        assert!(clock.elapsed() > first);
    }
}
