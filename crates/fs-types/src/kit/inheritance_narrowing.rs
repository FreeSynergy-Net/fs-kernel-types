//! Row K4 of the conformance check of kind sheets: the narrowing table.
//!
//! Pattern: Specification – one table of (inherited line, child line, refusal), run through `resolve`.

use super::inheritance::{field, sheet};
use crate::types_capnp::BasicType;
use crate::{
    CheckedName, DescriptionProblem as P, DimensionName, FieldDescription, PublishedKinds,
    TypeRegistry, Widening,
};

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
    let measure = |dim: Option<&str>| {
        let m = field("x", BasicType::Measure);
        dim.map_or(m.clone(), |d| m.dimension(DimensionName::parse(d).unwrap()))
    };
    vec![
        (
            measure(Some("mass")),
            measure(Some("length")),
            Some(Widening::DimensionChanged),
        ),
        (
            measure(Some("mass")),
            measure(None),
            Some(Widening::DimensionDropped),
        ),
        (measure(None), measure(Some("mass")), None),
        (measure(Some("mass")), measure(Some("mass")), None),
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
pub(super) fn narrowing(published: &dyn PublishedKinds) -> bool {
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
