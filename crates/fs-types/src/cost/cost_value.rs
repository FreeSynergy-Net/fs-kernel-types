//! `Cost`: one admitted cost of one kind.
//!
//! Pattern: Value Object (parse once at the edge) - the kind it was admitted to, the exact quantity and the role it counts
//! for. Only [`CostKind::admit`](super::CostKind::admit) builds one, so a cost in hand is always a cost of its kind.

use super::{CostKindName, RoleRef};
use crate::Quantity;

/// Pattern: Value Object - a quantity proven to suit its cost kind (unit, steps, role).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cost {
    kind: CostKindName,
    quantity: Quantity,
    role: Option<RoleRef>,
}

impl Cost {
    /// Only [`CostKind::admit`](super::CostKind::admit) calls this, after every rule of the kind held.
    pub(super) fn admitted(kind: CostKindName, quantity: Quantity, role: Option<RoleRef>) -> Self {
        Self {
            kind,
            quantity,
            role,
        }
    }

    /// The kind it was admitted to.
    #[must_use]
    pub fn kind(&self) -> &CostKindName {
        &self.kind
    }

    /// The exact quantity, as entered.
    #[must_use]
    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    /// The role it counts for, when the kind splits by role.
    #[must_use]
    pub fn role(&self) -> Option<&RoleRef> {
        self.role.as_ref()
    }
}
