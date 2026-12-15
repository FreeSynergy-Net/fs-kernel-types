//! Row K10 of the resolution check: a kind that allows one parent only.
//!
//! Pattern: Specification – what the lineage marker means wherever it is resolved: a second parent below a marked kind
//! is refused (also for a grandchild), a two-parent kind outside it still resolves, and a published `Profile` is the
//! marked base of its sort.

use super::inheritance::{field, kind, sheet};
use crate::types_capnp::{BasicType, Lineage};
use crate::{DescriptionProblem as P, KindName, KindSheet, PublishedKinds, TypeRegistry};

fn marked(name: &str) -> KindSheet {
    sheet(name, vec![field("one", BasicType::Text)], &[]).lineage(Lineage::Single)
}

fn plain(name: &str, parents: &[&str]) -> KindSheet {
    sheet(name, vec![], parents)
}

fn refused(
    sheets: Vec<KindSheet>,
    published: &dyn PublishedKinds,
    kind_: &str,
    under: &str,
) -> bool {
    let mut reg = TypeRegistry::new();
    reg.resolve(sheets, published).err()
        == Some(P::SecondParent {
            kind: kind(kind_),
            under: kind(under),
        })
}

/// K10a, K10b: two parents below a marked kind are refused, and so are two parents below a grandchild of it.
fn second_parent(published: &dyn PublishedKinds) -> bool {
    let direct = vec![
        marked("KitSingle"),
        plain("KitPlain", &[]),
        plain("KitTwo", &["KitSingle", "KitPlain"]),
    ];
    let inherited = vec![
        marked("KitSingle"),
        plain("KitPlain", &[]),
        plain("KitMid", &["KitSingle"]),
        plain("KitTwo", &["KitPlain", "KitMid"]),
    ];
    refused(direct, published, "KitTwo", "KitSingle")
        && refused(inherited, published, "KitTwo", "KitMid")
}

/// K10c: one parent below a marked kind resolves and carries the marker; two parents outside it still resolve.
fn no_regression(published: &dyn PublishedKinds) -> bool {
    let mut reg = TypeRegistry::new();
    let batch = vec![
        marked("KitSingle"),
        plain("KitMid", &["KitSingle"]),
        plain("KitA", &[]),
        plain("KitB", &[]),
        plain("KitC", &["KitA", "KitB"]),
    ];
    reg.resolve(batch, published).is_ok()
        && reg
            .get("KitMid")
            .is_some_and(|d| d.lineage() == Lineage::Single)
        && reg
            .get("KitC")
            .is_some_and(|d| d.lineage() == Lineage::Many)
}

/// K10d: a published `Profile` extends exactly `Object`, has the fields of `Object` and no command, and is marked.
fn profile_base(published: &dyn PublishedKinds) -> bool {
    let Some(profile) = published.kind(&KindName::profile()) else {
        return true;
    };
    let object = published.kind(&KindName::object());
    profile.validate().is_ok()
        && profile.parents() == [KindName::object()]
        && profile.commands.is_empty()
        && profile.lineage() == Lineage::Single
        && object.is_some_and(|o| o.fields == profile.fields)
}

/// K10: the three scenarios and the base kind.
pub(super) fn lineage(published: &dyn PublishedKinds) -> bool {
    second_parent(published) && no_regression(published) && profile_base(published)
}
