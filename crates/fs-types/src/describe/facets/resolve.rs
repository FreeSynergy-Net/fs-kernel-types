//! Resolving the facets a kind extends.
//!
//! Pattern: Template Method over the `extends` graph – walk each named facet once (parents first), union its parts, then the ONE check:
//! no joined set is forbidden. The conflict names both paths (no silent winner).

use std::collections::{BTreeMap, BTreeSet};

use super::{FacetProblem, FacetSheet, ResolvedFacets, SetRef};
use crate::KindName;

struct Walk<'a> {
    by_name: &'a BTreeMap<KindName, FacetSheet>,
    seen: BTreeSet<KindName>,
    joined: BTreeMap<String, (SetRef, Vec<KindName>)>,
    forbidden: BTreeMap<String, Vec<KindName>>,
    out: ResolvedFacets,
}

impl Walk<'_> {
    fn visit(&mut self, kind: &KindName, path: &mut Vec<KindName>) -> Result<(), FacetProblem> {
        if path.contains(kind) {
            return Err(FacetProblem::Cycle(kind.clone()));
        }
        let Some(sheet) = self.by_name.get(kind) else {
            return Ok(());
        };
        path.push(kind.clone());
        for parent in &sheet.extends {
            self.visit(parent, path)?;
        }
        if self.seen.insert(kind.clone()) {
            self.take(sheet, path);
        }
        path.pop();
        Ok(())
    }

    fn take(&mut self, sheet: &FacetSheet, path: &[KindName]) {
        for set in &sheet.sets {
            let entry = self
                .joined
                .entry(set.name().to_owned())
                .or_insert_with(|| (set.clone(), path.to_vec()));
            if set.version() > entry.0.version() {
                entry.0 = set.clone();
            }
        }
        for name in &sheet.forbids {
            self.forbidden
                .entry(name.clone())
                .or_insert_with(|| path.to_vec());
        }
        self.out.audience.extend(sheet.audience.clone());
        self.out.requires_store.extend(sheet.requires_store.clone());
    }
}

/// The union of the facets named by `extends` (a name that is not an entry of the data is an ordinary kind and adds nothing).
///
/// # Errors
/// [`FacetProblem::Forbidden`] when a joined set is forbidden by another facet; [`FacetProblem::Cycle`] on a loop.
pub(super) fn resolve(
    by_name: &BTreeMap<KindName, FacetSheet>,
    extends: &[KindName],
) -> Result<ResolvedFacets, FacetProblem> {
    let mut walk = Walk {
        by_name,
        seen: BTreeSet::new(),
        joined: BTreeMap::new(),
        forbidden: BTreeMap::new(),
        out: ResolvedFacets::default(),
    };
    for kind in extends {
        walk.visit(kind, &mut Vec::new())?;
    }
    if let Some((set, (_, joined_by))) = walk
        .joined
        .iter()
        .find(|(name, _)| walk.forbidden.contains_key(*name))
    {
        return Err(FacetProblem::Forbidden {
            set: set.clone(),
            joined_by: joined_by.clone(),
            forbidden_by: walk.forbidden[set].clone(),
        });
    }
    let mut out = walk.out;
    out.sets = walk.joined.into_values().map(|(set, _)| set).collect();
    out.forbids = walk.forbidden.into_keys().collect();
    out.audience.sort();
    out.audience.dedup();
    out.requires_store.sort();
    out.requires_store.dedup();
    Ok(out)
}
