//! `EntrySteps`: the list of values a person may ENTER for a cost kind (Fibonacci points: 1, 2, 3, 5, 8, 13, 21).
//!
//! Pattern: Value Object - the list and the one rule "is this value on it" live together; the caller tells the steps to
//! check a value ([`EntrySteps::admits`]) and gets yes or no, it never walks the list itself. These are NOT a measurement
//! scale ([`Scale`](crate::Scale): linear, affine, log; multiplication); the two words never mix.

use crate::{Decimal, Exact};

/// The values that may be entered for a kind. Never empty (checked where it is made).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntrySteps {
    values: Vec<Decimal>,
}

impl EntrySteps {
    /// The steps made of these values, or `None` when the list is empty (a kind with steps must list some).
    #[must_use]
    pub fn new(values: Vec<Decimal>) -> Option<Self> {
        if values.is_empty() {
            None
        } else {
            Some(Self { values })
        }
    }

    /// Whether the value equals one of the steps (by number: `3` and `3.0` are the same step).
    #[must_use]
    pub fn admits(&self, value: &Decimal) -> bool {
        let entered = Exact::from_decimal(value);
        self.values
            .iter()
            .any(|step| Exact::from_decimal(step) == entered)
    }

    /// The steps in the order of the entry.
    #[must_use]
    pub fn values(&self) -> &[Decimal] {
        &self.values
    }
}
