//! Leaving the template: the template is deleted or the instance detaches.
//!
//! Pattern: Prototype (copy on detach) – the instance keeps what it showed, as its own values; sensitive fields are
//! Empty unless the owner ticked to keep them.

use super::{FieldStates, Resolved, Sensitivity, TemplateRule};
use crate::PartName;
use std::collections::BTreeSet;

impl<V: Clone> FieldStates<V> {
    /// The states after the template is gone (D13). Every inherited ordinary field becomes an own value (what the
    /// instance showed before). An inherited SENSITIVE field becomes Empty, unless its name is in `keep` (the visible
    /// tick): copying it would multiply sensitive data into every child exactly when the owner may be removing it.
    /// Fields that were own or Empty stay as they are. Nothing is inherited afterwards.
    #[must_use]
    pub fn detached(
        &self,
        template: &Resolved<V>,
        rule: &dyn TemplateRule<V>,
        keep: &BTreeSet<PartName>,
    ) -> Self {
        let mut own = self.own.clone();
        for name in &self.inherited {
            let wanted = rule.sensitivity(name) == Sensitivity::Open || keep.contains(name);
            if let (true, Some(v)) = (wanted, template.value(name)) {
                own.insert(name.clone(), v.clone());
            }
        }
        Self {
            own,
            inherited: BTreeSet::new(),
        }
    }

    /// The inherited sensitive fields that the owner may tick to keep: the list the form shows when the template goes.
    #[must_use]
    pub fn keepable(&self, rule: &dyn TemplateRule<V>) -> Vec<PartName> {
        self.inherited
            .iter()
            .filter(|n| rule.sensitivity(n) == Sensitivity::Sensitive)
            .cloned()
            .collect()
    }
}
