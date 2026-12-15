//! `FieldStates`: the owner's form of an instance's fields.
//!
//! Pattern: Prototype – an instance's own part resolved over its template's resolved values; holds no template
//! reference and no owner.

use super::{FieldState, FieldStateProblem, Resolved, StartState, TemplateRule};
use crate::PartName;
use std::collections::{BTreeMap, BTreeSet};

/// The own part of an instance. Storage: `own` values and the names that `inherited`; a name in neither is Empty, so a
/// field added to the template later is Empty here, by representation. There is no "inherit all" and never will be.
/// Owner side only: a reader gets [`Resolved`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldStates<V> {
    pub(super) own: BTreeMap<PartName, V>,
    pub(super) inherited: BTreeSet<PartName>,
}

impl<V: Clone> FieldStates<V> {
    /// An instance with no template: every field Empty.
    #[must_use]
    pub fn without_template() -> Self {
        Self {
            own: BTreeMap::new(),
            inherited: BTreeSet::new(),
        }
    }

    /// An instance that has just chosen a template with these fields: each starts as the rule says (a sensitive field
    /// Empty). A field not listed here is Empty.
    #[must_use]
    pub fn adopting(fields: &[PartName], rule: &dyn TemplateRule<V>) -> Self {
        let inherited = fields
            .iter()
            .filter(|f| rule.start(f) == StartState::Inherit)
            .cloned()
            .collect();
        Self {
            own: BTreeMap::new(),
            inherited,
        }
    }

    /// Rebuilds the object from what a store holds.
    ///
    /// # Errors
    /// [`FieldStateProblem::InBothStates`] when a name is in both.
    pub fn restore(
        own: BTreeMap<PartName, V>,
        inherited: BTreeSet<PartName>,
    ) -> Result<Self, FieldStateProblem> {
        match inherited.iter().find(|n| own.contains_key(*n)) {
            Some(name) => Err(FieldStateProblem::InBothStates(name.clone())),
            None => Ok(Self { own, inherited }),
        }
    }

    /// The own values, for the store.
    #[must_use]
    pub fn own_values(&self) -> &BTreeMap<PartName, V> {
        &self.own
    }

    /// The names that inherit, for the store.
    #[must_use]
    pub fn inherited_names(&self) -> &BTreeSet<PartName> {
        &self.inherited
    }

    /// The state of one field, for the owner's form. A name the object never heard of is Empty.
    #[must_use]
    pub fn state(&self, field: &PartName) -> FieldState<&V> {
        if let Some(v) = self.own.get(field) {
            FieldState::Own(v)
        } else if self.inherited.contains(field) {
            FieldState::Inherit
        } else {
            FieldState::Empty
        }
    }

    /// Sets one field. Checked on EVERY write; a refused write changes nothing.
    ///
    /// # Errors
    /// [`FieldStateProblem::NoTemplate`] / [`FieldStateProblem::NotInTemplate`] for Inherit that has nothing to inherit;
    /// what the rule says for an own value (a permit refuses a wider one).
    pub fn set(
        &mut self,
        field: PartName,
        to: FieldState<V>,
        template: Option<&Resolved<V>>,
        rule: &dyn TemplateRule<V>,
    ) -> Result<(), FieldStateProblem> {
        match to {
            FieldState::Inherit => {
                let t = template.ok_or_else(|| FieldStateProblem::NoTemplate(field.clone()))?;
                if t.value(&field).is_none() {
                    return Err(FieldStateProblem::NotInTemplate(field));
                }
                self.own.remove(&field);
                self.inherited.insert(field);
            }
            FieldState::Own(v) => {
                rule.admits_own(&field, &v, template.and_then(|t| t.value(&field)))?;
                self.inherited.remove(&field);
                self.own.insert(field, v);
            }
            FieldState::Empty => {
                self.own.remove(&field);
                self.inherited.remove(&field);
            }
        }
        Ok(())
    }

    /// The values to show, resolved ONE level over the template's resolved values (the store recurses). An own value the
    /// rule no longer admits (its description was narrowed) is left out, never shown; [`Self::unfit`] reports it.
    #[must_use]
    pub fn resolve(
        &self,
        template: Option<&Resolved<V>>,
        rule: &dyn TemplateRule<V>,
    ) -> Resolved<V> {
        let mut values = BTreeMap::new();
        for name in &self.inherited {
            if let Some(v) = template.and_then(|t| t.value(name)) {
                values.insert(name.clone(), v.clone());
            }
        }
        for (name, v) in &self.own {
            if rule
                .admits_own(name, v, template.and_then(|t| t.value(name)))
                .is_ok()
            {
                values.insert(name.clone(), v.clone());
            }
        }
        Resolved::new(values)
    }

    /// The own values [`Self::resolve`] leaves out, with the reason, for the owner's form.
    #[must_use]
    pub fn unfit(
        &self,
        template: Option<&Resolved<V>>,
        rule: &dyn TemplateRule<V>,
    ) -> Vec<(PartName, FieldStateProblem)> {
        self.own
            .iter()
            .filter_map(|(name, v)| {
                rule.admits_own(name, v, template.and_then(|t| t.value(name)))
                    .err()
                    .map(|why| (name.clone(), why))
            })
            .collect()
    }
}
