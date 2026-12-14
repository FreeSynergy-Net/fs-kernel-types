//! Helpers of the kind sheet tests.
//!
//! Pattern: Builder (test data) – sheets and registries made in one line.
#![allow(dead_code)]

use fs_kernel_types::{
    BaseKinds, BasicType, CheckedName, CommandDescription, DescriptionProblem as P,
    FieldDescription, KindName, KindSheet, PartName, TypeDescription, TypeRegistry,
};

pub fn kind(n: &str) -> KindName {
    KindName::parse(n).unwrap()
}

pub fn part(n: &str) -> PartName {
    PartName::parse(n).unwrap()
}

pub fn f(name: &str) -> FieldDescription {
    FieldDescription::new(name, BasicType::Text).label(&format!("t.{name}"))
}

pub fn sheet(name: &str, fields: Vec<FieldDescription>, parents: &[&str]) -> KindSheet {
    sheet_with(name, fields, vec![], parents)
}

pub fn sheet_with(
    name: &str,
    fields: Vec<FieldDescription>,
    commands: Vec<CommandDescription>,
    parents: &[&str],
) -> KindSheet {
    let mut d = TypeDescription::new(name, "fs-test", "Test", "t");
    for x in fields {
        d = d.field(x);
    }
    for c in commands {
        d = d.command(c);
    }
    let mut s = KindSheet::new(d).unwrap();
    for p in parents {
        s = s.extends(kind(p));
    }
    s
}

pub fn resolve(sheets: Vec<KindSheet>) -> Result<TypeRegistry, P> {
    let mut r = TypeRegistry::new();
    r.resolve(sheets, &BaseKinds)?;
    Ok(r)
}

pub fn names(r: &TypeRegistry, kind: &str) -> Vec<String> {
    r.get(kind)
        .unwrap()
        .fields
        .iter()
        .map(|x| x.name.clone())
        .collect()
}

pub fn root() -> KindSheet {
    sheet("Root", vec![f("id").required().read_only(), f("name")], &[])
}
