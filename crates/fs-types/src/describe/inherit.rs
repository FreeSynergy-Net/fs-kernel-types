//! The union of the parts a kind inherits and its own.
//!
//! Pattern: Template Method – parents first in listed order (each parent already resolved, so depth first), the first
//! occurrence kept, a restated field stays at its inherited place, own new parts last. Every conflict is refused
//! (`DescriptionProblem`), never settled silently.

use super::{
    CommandDescription, DescriptionProblem as P, FieldDescription, KindSheet, TypeDescription,
};
use crate::types_capnp::Lineage;
use crate::{CheckedName, KindName, PartName};

fn part_name(name: &str) -> Result<PartName, P> {
    PartName::parse(name).map_err(|_| P::BadName(name.to_owned()))
}

/// One name with the distinct versions the parents brought, each with the parent it came from.
struct Slot<T> {
    name: String,
    versions: Vec<(KindName, T)>,
}

fn slot_of<'a, T>(slots: &'a mut [Slot<T>], name: &str) -> Option<&'a mut Slot<T>> {
    slots.iter_mut().find(|s| s.name == name)
}

fn fields(
    kind: &KindName,
    parents: &[(KindName, &TypeDescription)],
    own: &[FieldDescription],
) -> Result<Vec<FieldDescription>, P> {
    let mut slots: Vec<Slot<FieldDescription>> = Vec::new();
    for (parent, description) in parents {
        for f in &description.fields {
            match slot_of(&mut slots, &f.name) {
                Some(slot) if slot.versions.iter().any(|(_, v)| v == f) => {}
                Some(slot) => slot.versions.push((parent.clone(), f.clone())),
                None => slots.push(Slot {
                    name: f.name.clone(),
                    versions: vec![(parent.clone(), f.clone())],
                }),
            }
        }
    }
    for line in own {
        match slot_of(&mut slots, &line.name) {
            Some(slot) => {
                let field = part_name(&line.name)?;
                for (_, inherited) in &slot.versions {
                    line.narrows(inherited)
                        .map_err(|widening| P::NotNarrowing {
                            kind: kind.clone(),
                            field: field.clone(),
                            widening,
                        })?;
                }
                // The child's line settles the field, also between disagreeing parents.
                slot.versions = vec![(kind.clone(), line.clone())];
            }
            None => slots.push(Slot {
                name: line.name.clone(),
                versions: vec![(kind.clone(), line.clone())],
            }),
        }
    }
    slots
        .into_iter()
        .map(|slot| {
            settled(slot, |field, first, second| P::ParentsDisagree {
                kind: kind.clone(),
                field,
                first,
                second,
            })
        })
        .collect()
}

/// The one version of a slot, or the disagreement of its first two.
fn settled<T>(
    slot: Slot<T>,
    disagree: impl FnOnce(PartName, KindName, KindName) -> P,
) -> Result<T, P> {
    let mut versions = slot.versions.into_iter();
    let (first, value) = versions.next().expect("a slot has a version");
    match versions.next() {
        None => Ok(value),
        Some((second, _)) => Err(disagree(part_name(&slot.name)?, first, second)),
    }
}

fn commands(
    kind: &KindName,
    parents: &[(KindName, &TypeDescription)],
    own: &[CommandDescription],
) -> Result<Vec<CommandDescription>, P> {
    let mut slots: Vec<Slot<CommandDescription>> = Vec::new();
    for (parent, description) in parents {
        for c in &description.commands {
            let c = c.rebound(parent, kind);
            match slot_of(&mut slots, &c.name) {
                Some(slot) if slot.versions.iter().any(|(_, v)| *v == c) => {}
                Some(slot) => slot.versions.push((parent.clone(), c)),
                None => slots.push(Slot {
                    name: c.name.clone(),
                    versions: vec![(parent.clone(), c)],
                }),
            }
        }
    }
    if let Some(c) = own.iter().find(|c| slots.iter().any(|s| s.name == c.name)) {
        return Err(P::CommandRedefined {
            kind: kind.clone(),
            command: part_name(&c.name)?,
        });
    }
    let mut out = slots
        .into_iter()
        .map(|slot| {
            settled(slot, |command, first, second| P::CommandsDisagree {
                kind: kind.clone(),
                command,
                first,
                second,
            })
        })
        .collect::<Result<Vec<_>, P>>()?;
    out.extend(own.iter().cloned());
    Ok(out)
}

impl KindSheet {
    /// The description this sheet resolves to, given its parents (already resolved, in listed order).
    pub(super) fn inherit(
        &self,
        parents: &[(KindName, &TypeDescription)],
    ) -> Result<TypeDescription, P> {
        let own = self.own();
        let mut out = TypeDescription::new(&own.name, &own.program, &own.standard, &own.label);
        out.fields = fields(self.kind(), parents, &own.fields)?;
        out.commands = commands(self.kind(), parents, &own.commands)?;
        out.extends = self.parents().to_vec();
        let inherited = parents.iter().any(|(_, p)| p.lineage() == Lineage::Single);
        out.lineage = if inherited || own.lineage == Lineage::Single {
            Lineage::Single
        } else {
            Lineage::Many
        };
        Ok(out)
    }
}
