//! How many.
//!
//! Pattern: Value Object - a closed pair (fewest, most). The same shape as `forms::Count` of fs-interfaces, which stands
//! above this crate and can re-export this one, so that there is one type.

/// Pattern: Value Object - from `min` to `max` values (`None` = no upper limit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    /// Fewest.
    pub min: u32,
    /// Most.
    pub max: Option<u32>,
}

impl Count {
    /// Whether `n` values are within the count.
    #[must_use]
    pub fn allows(&self, n: usize) -> bool {
        todo!("CV-1 body, after the trait review: {n}")
    }
}
