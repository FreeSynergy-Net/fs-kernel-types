//! The conformance check of the resolution of kind sheets: what every [`PublishedKinds`] keeps, run by the test of each.
//!
//! Pattern: Specification – one check (rows K1 to K10 of the trait review of the module sheet), run by every implementor
//! of [`PublishedKinds`] and by the resolver itself. Every scenario lives in its own batch, so the answer of the
//! published kinds only matters for names the scenarios do not define (`KitMissing`).

use super::inheritance_creative_work::creative_work_base;
use super::inheritance_lineage::lineage;
use super::inheritance_narrowing::narrowing;
use super::inheritance_object::object_base;
use crate::types_capnp::BasicType;
use crate::{
    CheckedName, CommandDescription, CommandKind, DescriptionProblem as P, FieldDescription,
    KindName, KindSheet, PublishedKinds, TypeDescription, TypeRegistry, WholeKind,
};

/// Which row is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InheritRule {
    /// K1: the order of the fields is not parents first, listed order, own last, or differs between two runs.
    Order,
    /// K2: a cycle in a batch is not refused with its path.
    Cycle,
    /// K3: a parent nobody knows is not refused.
    UnknownParent,
    /// K4: a row of the narrowing table is answered wrong.
    Narrowing,
    /// K5: a diamond with disagreeing parents is admitted, or a child line that narrows both is refused.
    Diamond,
    /// K6: an inherited command does not work on the child (input or result), or a redefined one is admitted.
    Commands,
    /// K7: a resolved description and a flat one with the same fields give another whole kind.
    WholeKind,
    /// K8: the published `Object` (when published) is not a valid kind with no parents and no commands, every field
    /// read-only, or a kind that extends it does not list its fields first.
    ObjectBase,
    /// K9: the published `CreativeWork` (when published) does not extend exactly `Object`, has commands, does not list
    /// the fields of `Object` first and unchanged, or has a read-only field of its own.
    CreativeWorkBase,
    /// K10: a second parent below a kind that allows one parent only (`Profile`, or a kit kind with the marker) is
    /// admitted, a two-parent kind outside it is refused, or a published `Profile` is not the marked base of `Object`.
    Lineage,
}

/// Pattern: Value Object – one broken row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InheritFault {
    /// The row.
    pub rule: InheritRule,
}

pub(super) fn kind(name: &str) -> KindName {
    KindName::parse(name).expect("a kit name")
}

pub(super) fn field(name: &str, basic: BasicType) -> FieldDescription {
    FieldDescription::new(name, basic).label(&format!("kit.{}", name.to_lowercase()))
}

pub(super) fn sheet(name: &str, fields: Vec<FieldDescription>, parents: &[&str]) -> KindSheet {
    let mut own = TypeDescription::new(name, "fs-kit", "Kit", "kit");
    for f in fields {
        own = own.field(f);
    }
    let mut s = KindSheet::new(own).expect("a kit sheet");
    for p in parents {
        s = s.extends(kind(p));
    }
    s
}

fn names(d: &TypeDescription) -> Vec<&str> {
    d.fields.iter().map(|f| f.name.as_str()).collect()
}

/// K1: parents first in listed order, each once, own last; the same bytes on every run.
fn order(published: &dyn PublishedKinds) -> bool {
    let batch = || {
        vec![
            sheet(
                "KitRoot",
                vec![
                    field("id", BasicType::Text).required(),
                    field("name", BasicType::Text),
                ],
                &[],
            ),
            sheet("KitB", vec![field("bField", BasicType::Text)], &["KitRoot"]),
            sheet("KitC", vec![field("cField", BasicType::Text)], &["KitRoot"]),
            sheet(
                "KitD",
                vec![field("own", BasicType::Text)],
                &["KitB", "KitC"],
            ),
        ]
    };
    let run = || {
        let mut reg = TypeRegistry::new();
        reg.resolve(batch(), published).map(|r| r.catalog_file())
    };
    let mut reg = TypeRegistry::new();
    let Ok(_) = reg.resolve(batch(), published) else {
        return false;
    };
    let ok = reg.get("KitD").is_some_and(|d| {
        names(d) == ["id", "name", "bField", "cField", "own"]
            && d.parents() == [kind("KitB"), kind("KitC")]
    });
    ok && matches!((run(), run()), (Ok(a), Ok(b)) if a == b)
}

/// K2: the cycle with its path.
fn cycle(published: &dyn PublishedKinds) -> bool {
    let mut reg = TypeRegistry::new();
    let r = reg.resolve(
        vec![
            sheet("KitA", vec![], &["KitB"]),
            sheet("KitB", vec![], &["KitA"]),
        ],
        published,
    );
    matches!(r.err(), Some(P::Cycle(path)) if path == [kind("KitA"), kind("KitB"), kind("KitA")])
        && reg.is_empty()
}

/// K3: a parent that is not there.
fn unknown_parent(published: &dyn PublishedKinds) -> bool {
    let mut reg = TypeRegistry::new();
    let r = reg.resolve(vec![sheet("KitA", vec![], &["KitMissing"])], published);
    r.err()
        == Some(P::UnknownParent {
            kind: kind("KitA"),
            parent: kind("KitMissing"),
        })
}

fn diamond(published: &dyn PublishedKinds) -> bool {
    let parents = || {
        vec![
            sheet("KitB", vec![field("x", BasicType::Text)], &[]),
            sheet("KitC", vec![field("x", BasicType::Text).required()], &[]),
        ]
    };
    let refused = |own: Vec<FieldDescription>| {
        let mut batch = parents();
        batch.push(sheet("KitD", own, &["KitB", "KitC"]));
        TypeRegistry::new().resolve(batch, published).err()
    };
    refused(vec![])
        == Some(P::ParentsDisagree {
            kind: kind("KitD"),
            field: crate::PartName::parse("x").expect("a part name"),
            first: kind("KitB"),
            second: kind("KitC"),
        })
        && refused(vec![field("x", BasicType::Text).required()]).is_none()
}

fn self_command(name: &str, kind_name: &str) -> CommandDescription {
    CommandDescription::new(name, CommandKind::Create, "kit.command")
        .input(field("item", BasicType::Reference).target(kind_name))
        .result(field("done", BasicType::Reference).target(kind_name))
}

/// K6: input and result of an inherited command point to the child; a redefined command is refused.
fn commands(published: &dyn PublishedKinds) -> bool {
    let mut parent = TypeDescription::new("KitRoot", "fs-kit", "Kit", "kit");
    parent = parent.command(self_command("touch", "KitRoot"));
    let root = KindSheet::new(parent).expect("a kit sheet");
    let child = sheet("KitChild", vec![], &["KitRoot"]);
    let mut reg = TypeRegistry::new();
    let Ok(_) = reg.resolve(vec![root.clone(), child], published) else {
        return false;
    };
    let rebound = reg.get("KitChild").is_some_and(|d| {
        d.find_command("touch").is_some_and(|c| {
            c.input
                .iter()
                .chain(&c.result)
                .all(|f| f.target == "KitChild")
        }) && d.record_commands().iter().any(|c| c.name == "touch")
    });
    let mut again = TypeDescription::new("KitChild", "fs-kit", "Kit", "kit");
    again = again.command(self_command("touch", "KitChild"));
    let redefined = TypeRegistry::new()
        .resolve(
            vec![
                root,
                KindSheet::new(again)
                    .expect("a kit sheet")
                    .extends(kind("KitRoot")),
            ],
            published,
        )
        .err();
    rebound && matches!(redefined, Some(P::CommandRedefined { .. }))
}

/// K7: the resolved description and a flat one with the same fields give the same whole kind.
fn whole(published: &dyn PublishedKinds) -> bool {
    let mut reg = TypeRegistry::new();
    let Ok(_) = reg.resolve(
        vec![
            sheet(
                "KitRoot",
                vec![field("id", BasicType::Text).required()],
                &[],
            ),
            sheet(
                "KitChild",
                vec![field("own", BasicType::Text)],
                &["KitRoot"],
            ),
        ],
        published,
    ) else {
        return false;
    };
    let flat = TypeDescription::new("KitChild", "fs-kit", "Kit", "kit")
        .field(field("id", BasicType::Text).required())
        .field(field("own", BasicType::Text));
    reg.get("KitChild").is_some_and(|d| {
        WholeKind::of(d).ok() == WholeKind::of(&flat).ok() && WholeKind::of(d).is_ok()
    })
}

type Row = (InheritRule, fn(&dyn PublishedKinds) -> bool);

/// Runs the rows K1 to K10 against `published`. Empty answer = green. `published` must not know the names `KitRoot`, `KitA`,
/// `KitB`, `KitC`, `KitD`, `KitChild`, `KitMissing`, `KitSingle`, `KitPlain`, `KitMid` and `KitTwo`.
#[must_use]
pub fn run(published: &dyn PublishedKinds) -> Vec<InheritFault> {
    let rows: [Row; 10] = [
        (InheritRule::Order, order),
        (InheritRule::Cycle, cycle),
        (InheritRule::UnknownParent, unknown_parent),
        (InheritRule::Narrowing, narrowing),
        (InheritRule::Diamond, diamond),
        (InheritRule::Commands, commands),
        (InheritRule::WholeKind, whole),
        (InheritRule::ObjectBase, object_base),
        (InheritRule::CreativeWorkBase, creative_work_base),
        (InheritRule::Lineage, lineage),
    ];
    rows.into_iter()
        .filter(|(_, check)| !check(published))
        .map(|(rule, _)| InheritFault { rule })
        .collect()
}
