//! `PageCursor`, `Page`, `Capabilities`, `Problem`: what a topic call returns around its data.
//!
//! Pattern: Value object (plain results of a call). `PageCursor` is the opaque place to continue a list (the first
//! topic crates call it `Place`; here that name belongs to the `geo:` point, see `place.rs`).

use crate::TypeProblem;

/// An opaque place to continue a list from; only the provider that gave it can read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageCursor(pub String);

/// One page of a result.
#[derive(Clone, Debug)]
pub struct Page<T> {
    /// The entries of this page.
    pub items: Vec<T>,
    /// Where the next page starts; none at the end.
    pub next: Option<PageCursor>,
}

/// How many entries a page holds: when the caller names none, and the most. `max` is a FLOOR of the module: no settings profile
/// may raise it (stricter yes, weaker never).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize {
    default: u32,
    max: u32,
}

impl PageSize {
    /// A page of `default` entries when none is asked, never more than `max` (and never fewer than one).
    #[must_use]
    pub const fn new(default: u32, max: u32) -> Self {
        let max = if max == 0 { 1 } else { max };
        let default = if default == 0 || default > max {
            max
        } else {
            default
        };
        Self { default, max }
    }

    /// The shipped default: 100, at most 500. It is DATA a settings profile may lower, never raise.
    #[must_use]
    pub const fn standard() -> Self {
        Self::new(100, 500)
    }

    /// This size lowered to what `other` allows: the smaller default and the smaller max. A settings profile is read ONLY through
    /// this, so it can lower a module's size and never raise it (stricter yes, weaker never).
    #[must_use]
    pub const fn lowered_to(self, other: Self) -> Self {
        let default = if other.default < self.default {
            other.default
        } else {
            self.default
        };
        let max = if other.max < self.max {
            other.max
        } else {
            self.max
        };
        Self::new(default, max)
    }

    /// The size when none is asked.
    #[must_use]
    pub const fn default_size(self) -> u32 {
        self.default
    }

    /// The most a page may hold.
    #[must_use]
    pub const fn max(self) -> u32 {
        self.max
    }

    /// How many to give for a caller who asked `asked` (0 = nothing named): the default, or the ask cut to `max`.
    #[must_use]
    pub fn of(self, asked: u32) -> usize {
        (if asked == 0 {
            self.default
        } else {
            asked.min(self.max)
        }) as usize
    }
}

/// Where a page starts and how many entries it holds at most: made from the caller's ask and the [`PageSize`] of the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    skip: usize,
    take: usize,
}

impl PageRequest {
    /// A page that skips `skip` entries and holds as many as `size` allows for the ask `asked` (0 = nothing named).
    #[must_use]
    pub fn asked(skip: usize, asked: u32, size: PageSize) -> Self {
        Self {
            skip,
            take: size.of(asked),
        }
    }

    /// How many entries to skip.
    #[must_use]
    pub const fn skip(self) -> usize {
        self.skip
    }

    /// How many entries to give at most.
    #[must_use]
    pub const fn take(self) -> usize {
        self.take
    }
}

/// What a provider offers, per capability name (`event.create`, `person.read` …): `true` = offered.
#[derive(Clone, Debug, Default)]
pub struct Capabilities(pub Vec<(String, bool)>);

/// One failed check at a field. `reason` is a code, never a sentence (ADR 0057).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The field the check failed at.
    pub field: String,
    /// The code (see [`TypeProblem::code`] for a basic type).
    pub reason: String,
}

impl Problem {
    /// A field problem from the code of a basic-type problem.
    #[must_use]
    pub fn from_type(field: &str, problem: TypeProblem) -> Self {
        Self {
            field: field.to_owned(),
            reason: problem.code().to_owned(),
        }
    }
}
