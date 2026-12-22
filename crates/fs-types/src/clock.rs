//! `Clock`, `Monotonic`: the two ideas of "time passes" that every crate used to write for itself.
//!
//! Pattern: Strategy (two small seams, §7a.8 define once). `Clock` is the WALL instant (`Utc`: what a calendar shows, may jump);
//! `Monotonic` is the elapsed time since its own start (never goes back: use it for timeouts and measuring). One "now" type for
//! everyone: [`Utc`]. The steppable test clocks live in `fs-kernel-types-conformance`; [`FixedClock`] is a real clock (a view
//! pinned to one day).

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::Utc;

/// The wall clock: the instant now, in UTC.
pub trait Clock: Send + Sync {
    /// The instant now.
    fn now(&self) -> Utc;

    /// The instant this clock always says, or `None` for a clock that runs. A view of made-up data (a sample, a picture) pins one day
    /// and a window can tell it from a real "now"; the default is a running clock.
    fn pinned(&self) -> Option<Utc> {
        None
    }
}

/// The clock of the machine.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Utc {
        let millis = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_millis()).unwrap_or(i64::MAX),
            Err(before) => i64::try_from(before.duration().as_millis()).map_or(i64::MIN, |m| -m),
        };
        Utc::from_millis(millis)
    }
}

/// A clock that always says the same instant (a view pinned to one day, a sample).
#[derive(Clone, Copy, Debug)]
pub struct FixedClock(Utc);

impl FixedClock {
    /// A clock stopped at `at`.
    #[must_use]
    pub const fn at(at: Utc) -> Self {
        Self(at)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> Utc {
        self.0
    }

    fn pinned(&self) -> Option<Utc> {
        Some(self.0)
    }
}

/// Elapsed time since the clock was made. It never goes back, whatever the wall clock does; it is only the seam over
/// [`std::time::Instant`] (no time type of its own).
pub trait Monotonic: Send + Sync {
    /// The time since this clock started; a later read is never smaller than an earlier one.
    fn elapsed(&self) -> Duration;
}

/// The monotonic clock of the machine, started when it is made.
#[derive(Clone, Copy, Debug)]
pub struct SystemMonotonic(Instant);

impl SystemMonotonic {
    /// Starts now.
    #[must_use]
    pub fn start() -> Self {
        Self(Instant::now())
    }
}

impl Monotonic for SystemMonotonic {
    fn elapsed(&self) -> Duration {
        self.0.elapsed()
    }
}
