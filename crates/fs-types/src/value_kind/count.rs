//! How many.
//!
//! Pattern: Value Object - a closed pair (fewest, most). The same shape as `forms::Count` of fs-interfaces, which stands
//! above this crate and is to re-export this one, so that there is one type.

/// Pattern: Value Object - from `min` to `max` values (`None` = no upper limit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    /// Fewest.
    pub min: u32,
    /// Most.
    pub max: Option<u32>,
}

impl Count {
    /// Whether `n` values are within the count (`min <= n` and `n <= max`).
    #[must_use]
    pub fn allows(&self, n: usize) -> bool {
        u32::try_from(n).is_ok_and(|n| n >= self.min && self.max.is_none_or(|m| n <= m))
    }
}
