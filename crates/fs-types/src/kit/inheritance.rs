//! The conformance check of the resolution of kind sheets: what every [`PublishedKinds`] keeps, run by the test of each.
//!
//! Pattern: Specification – one check (rows K1 to K7 of the trait review of the module sheet), run by every implementor
//! of [`PublishedKinds`] and by the resolver itself. Every scenario lives in its own batch, so the answer of the
//! published kinds only matters for names the scenarios do not define (`KitMissing`).

use crate::types_capnp::BasicType;
use crate::{
    CheckedName, CommandDescription, CommandKind, DescriptionProblem as P, FieldDescription,
    KindName, KindSheet, PublishedKinds, TypeDescription, TypeRegistry, WholeKind, Widening,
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
}

/// Pattern: Value Object – one broken row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct InheritFault {
    /// The row.
    pub rule: InheritRule,
}

fn kind(name: &str) -> KindName {
    KindName::parse(name).expect("a kit name")
}

fn field(name: &str, basic: BasicType) -> FieldDescription {
    FieldDescription::new(name, basic).label(&format!("kit.{}", name.to_lowercase()))
}

fn sheet(name: &str, fields: Vec<FieldDescription>, parents: &[&str]) -> KindSheet {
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

/// One row of the narrowing table: the inherited line, the child's line, the refusal (`None` = admitted).
fn narrowing_rows() -> Vec<(FieldDescription, FieldDescription, Option<Widening>)> {
    let t = |n: &str| field(n, BasicType::Text);
    let choice = |keys: &[&str]| field("x", BasicType::Choice).choices(keys);
    let reference = |target: &str| {
        let r = field("x", BasicType::Reference);
        if target.is_empty() {
            r
        } else {
            r.target(target)
        }
    };
    vec![
        (t("x"), field("x", BasicType::Name), Some(Widening::Basic)),
        (t("x"), t("x").multiple(), Some(Widening::Multiple)),
        (t("x").multiple(), t("x"), Some(Widening::Multiple)),
        (
            t("x").read_only(),
            t("x"),
            Some(Widening::ReadOnlyToEditable),
        ),
        (
            t("x").required(),
            t("x"),
            Some(Widening::RequiredToOptional),
        ),
        (
            choice(&["a", "b"]),
            choice(&["a", "c"]),
            Some(Widening::MoreChoices),
        ),
        (
            reference("Person"),
            reference("Task"),
            Some(Widening::WiderTarget),
        ),
        (
            reference("Person"),
            reference(""),
            Some(Widening::WiderTarget),
        ),
        (t("x"), t("x").required(), None),
        (t("x"), t("x").read_only(), None),
        (t("x"), t("x").label("kit.other"), None),
        (choice(&["a", "b"]), choice(&["a"]), None),
        (reference(""), reference("Person"), None),
        (reference("Person"), reference("Person"), None),
    ]
}

/// K4: every refused row is refused with its widening, every allowed row admitted.
fn narrowing(published: &dyn PublishedKinds) -> bool {
    narrowing_rows()
        .into_iter()
        .all(|(inherited, child, expected)| {
            let mut reg = TypeRegistry::new();
            let r = reg.resolve(
                vec![
                    sheet("KitRoot", vec![inherited], &[]),
                    sheet("KitChild", vec![child], &["KitRoot"]),
                ],
                published,
            );
            match (r, expected) {
                (Ok(_), None) => true,
                (Err(P::NotNarrowing { widening, .. }), Some(w)) => widening == w,
                _ => false,
            }
        })
}

/// K5: two parents that disagree are refused; a child line that narrows both settles it.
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

/// Runs the rows K1 to K7 against `published`. Empty answer = green. `published` must not know the names `KitRoot`, `KitA`,
/// `KitB`, `KitC`, `KitD`, `KitChild` and `KitMissing`.
#[must_use]
pub fn run(published: &dyn PublishedKinds) -> Vec<InheritFault> {
    let rows: [Row; 7] = [
        (InheritRule::Order, order),
        (InheritRule::Cycle, cycle),
        (InheritRule::UnknownParent, unknown_parent),
        (InheritRule::Narrowing, narrowing),
        (InheritRule::Diamond, diamond),
        (InheritRule::Commands, commands),
        (InheritRule::WholeKind, whole),
    ];
    rows.into_iter()
        .filter(|(_, check)| !check(published))
        .map(|(rule, _)| InheritFault { rule })
        .collect()
}
