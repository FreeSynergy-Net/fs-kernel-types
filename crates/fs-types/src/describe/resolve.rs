//! `TypeRegistry::resolve`: kind sheets in, resolved descriptions admitted.
//!
//! Pattern: Template Method – a batch of sheets is resolved parents first and admitted all together or not at all. A
//! cycle can only exist among sheets resolved together (published parents are already resolved and acyclic), which is
//! why the unit is the batch: the caller never orders sheets itself, so there is ONE resolver.

use std::collections::BTreeMap;

use super::validate::Mode;
use super::{DescriptionProblem as P, KindSheet, PublishedKinds, TypeDescription, TypeRegistry};
use crate::types_capnp::Lineage;
use crate::{CheckedName, KindName};

/// The state of one resolution: the sheets, the descriptions made so far and the kinds being resolved now.
struct Batch<'a> {
    sheets: &'a [KindSheet],
    at: BTreeMap<KindName, usize>,
    done: BTreeMap<KindName, TypeDescription>,
    path: Vec<KindName>,
}

impl<'a> Batch<'a> {
    fn new(
        sheets: &'a [KindSheet],
        registry: &TypeRegistry,
        published: &dyn PublishedKinds,
    ) -> Result<Self, P> {
        let mut at = BTreeMap::new();
        for (i, sheet) in sheets.iter().enumerate() {
            if at.insert(sheet.kind().clone(), i).is_some()
                || registry.get(sheet.kind().as_str()).is_some()
                || published.kind(sheet.kind()).is_some()
            {
                return Err(P::TypeExists(sheet.kind().to_string()));
            }
        }
        Ok(Self {
            sheets,
            at,
            done: BTreeMap::new(),
            path: Vec::new(),
        })
    }

    /// A parent that is not in the batch: this registry first, then the published kinds.
    fn outside<'r>(
        name: &KindName,
        registry: &'r TypeRegistry,
        published: &'r dyn PublishedKinds,
    ) -> Option<&'r TypeDescription> {
        registry.get(name.as_str()).or_else(|| published.kind(name))
    }

    /// The lineage rule, enforced HERE once: a kind with two or more parents is refused when it, or a parent (which
    /// carries the marker of its own ancestors), allows one parent only. The marker is data; no name is tested.
    fn one_lineage(
        kind: &KindName,
        sheet: &KindSheet,
        parents: &[(KindName, &TypeDescription)],
    ) -> Result<(), P> {
        if parents.len() < 2 {
            return Ok(());
        }
        let under = if sheet.own().lineage() == Lineage::Single {
            Some(kind)
        } else {
            parents
                .iter()
                .find(|(_, p)| p.lineage() == Lineage::Single)
                .map(|(name, _)| name)
        };
        match under {
            Some(under) => Err(P::SecondParent {
                kind: kind.clone(),
                under: under.clone(),
            }),
            None => Ok(()),
        }
    }

    fn resolve(
        &mut self,
        kind: &KindName,
        registry: &TypeRegistry,
        published: &dyn PublishedKinds,
    ) -> Result<(), P> {
        if self.done.contains_key(kind) {
            return Ok(());
        }
        let sheet = &self.sheets[self.at[kind]];
        self.path.push(kind.clone());
        let mut listed: Vec<&KindName> = Vec::new();
        for parent in sheet.parents() {
            if listed.contains(&parent) {
                return Err(P::Duplicate(format!("{kind}.extends.{parent}")));
            }
            listed.push(parent);
            if let Some(from) = self.path.iter().position(|k| k == parent) {
                let mut cycle = self.path[from..].to_vec();
                cycle.push(parent.clone());
                return Err(P::Cycle(cycle));
            }
            if self.at.contains_key(parent) {
                self.resolve(parent, registry, published)?;
            } else if Self::outside(parent, registry, published).is_none() {
                return Err(P::UnknownParent {
                    kind: kind.clone(),
                    parent: parent.clone(),
                });
            }
        }
        self.path.pop();
        let mut parents = Vec::new();
        for parent in sheet.parents() {
            let found = self
                .done
                .get(parent)
                .or_else(|| Self::outside(parent, registry, published));
            parents.push((parent.clone(), found.expect("checked above")));
        }
        Self::one_lineage(kind, sheet, &parents)?;
        let resolved = sheet.inherit(&parents)?;
        self.done.insert(kind.clone(), resolved);
        Ok(())
    }
}

impl TypeRegistry {
    /// Resolve `sheets` and admit them (a sheet may not carry a name the registry or `published` already answers, so
    /// `Object` and every published base cannot be shadowed within a batch): each parent first (in listed order, depth first, first occurrence kept, a
    /// restated field stays at its inherited place, own new parts last). A parent is looked up in the batch, then in this
    /// registry, then in `published`. All or nothing: on an error the registry is unchanged. Only the emitter and tests
    /// call this; a reader of a catalog never resolves.
    ///
    /// # Errors
    /// [`P::UnknownParent`], [`P::SecondParent`], [`P::Cycle`], [`P::ParentsDisagree`], [`P::CommandsDisagree`], [`P::NotNarrowing`],
    /// [`P::CommandRedefined`], a parent named twice ([`P::Duplicate`]), [`P::TypeExists`], or the defect of a resolved
    /// description.
    ///
    /// # Panics
    /// Never: every sheet of the batch was resolved before it is taken out.
    pub fn resolve(
        &mut self,
        sheets: Vec<KindSheet>,
        published: &dyn PublishedKinds,
    ) -> Result<&mut Self, P> {
        let mut batch = Batch::new(&sheets, self, published)?;
        for sheet in &sheets {
            batch.resolve(sheet.kind(), self, published)?;
        }
        let mut done = batch.done;
        let mut next = self.clone();
        for sheet in sheets {
            let description = done.remove(sheet.kind()).expect("resolved above");
            next.insert(description, Mode::Strict)?;
        }
        *self = next;
        Ok(self)
    }
}
