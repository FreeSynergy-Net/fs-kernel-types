//! Reading the facet data (TOML) into sheets, with the checks that need no resolution.
//!
//! Pattern: Parse, don't validate – the text becomes [`FacetSheet`]s once; names are checked here, so a sheet never holds a bad name.

use std::collections::BTreeSet;

use super::{FacetProblem, FacetSheet, SetRef};
use crate::{CheckedName, KindName};

fn name(text: &str) -> Result<KindName, FacetProblem> {
    KindName::parse(text).map_err(|_| FacetProblem::BadName(text.to_owned()))
}

fn names(value: Option<&toml::Value>) -> Result<Vec<KindName>, FacetProblem> {
    value
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .map(|v| name(v.as_str().unwrap_or_default()))
        .collect()
}

fn words(value: Option<&toml::Value>) -> Vec<String> {
    value
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

fn sets(value: Option<&toml::Value>, of: &str) -> Result<Vec<SetRef>, FacetProblem> {
    let bad = || FacetProblem::Unreadable(format!("{of}: a set needs `set` and `version`"));
    value
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .map(|e| {
            let set = e.get("set").and_then(toml::Value::as_str).ok_or_else(bad)?;
            let version = e
                .get("version")
                .and_then(toml::Value::as_integer)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(bad)?;
            Ok(SetRef::new(set, version))
        })
        .collect()
}

fn forbids(value: Option<&toml::Value>) -> Vec<String> {
    value
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| e.get("set")?.as_str().map(str::to_owned))
        .collect()
}

fn sheet(block: &toml::Value) -> Result<FacetSheet, FacetProblem> {
    let kind = name(
        block
            .get("kind")
            .and_then(toml::Value::as_str)
            .unwrap_or_default(),
    )?;
    Ok(FacetSheet {
        is_facet: block.get("facet").and_then(toml::Value::as_bool) == Some(true),
        extends: names(block.get("extends"))?,
        sets: sets(block.get("sets"), kind.as_str())?,
        forbids: forbids(block.get("forbids")),
        audience: block
            .get("audience")
            .and_then(toml::Value::as_str)
            .map(str::to_owned),
        requires_store: words(block.get("requires_store")),
        kind,
    })
}

/// Every `[[kinds]]` entry of `data`, in file order; a name twice, a bad name, an unknown parent are refused.
pub(super) fn read(data: &str) -> Result<Vec<FacetSheet>, FacetProblem> {
    let table: toml::Table = data
        .parse()
        .map_err(|e: toml::de::Error| FacetProblem::Unreadable(e.to_string()))?;
    let sheets = table
        .get("kinds")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .map(sheet)
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = BTreeSet::new();
    for s in &sheets {
        if !seen.insert(s.kind.clone()) {
            return Err(FacetProblem::Duplicate(s.kind.clone()));
        }
    }
    for s in &sheets {
        if let Some(parent) = s.extends.iter().find(|p| !seen.contains(*p)) {
            return Err(FacetProblem::UnknownParent {
                kind: s.kind.clone(),
                parent: parent.clone(),
            });
        }
    }
    Ok(sheets)
}
