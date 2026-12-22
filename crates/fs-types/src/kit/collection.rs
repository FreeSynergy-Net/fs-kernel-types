//! The kit of the base kind `Collection`: what a collection has beyond an object.
//!
//! Pattern: Value Object (compile-time Builder) – `kit::COLLECTION` is const data, the one source of the own fields of
//! the base kind `Collection` (AS2 `Collection`), which extends `Object`. `OrderedCollection` (AS2) extends `Collection`
//! and `List` extends `OrderedCollection`; both add no field. The members themselves are NOT a field: the host serves
//! them through the function set `items@1` (`ordering@1` for the ordered kinds), declared on the sheet of the kind.

use super::{Kit, KitField};
use crate::types_capnp::BasicType as B;

/// The standard of the base kind `Collection`.
pub const COLLECTION_STANDARD: &str =
    "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-collection";

/// The standard of the base kind `OrderedCollection`.
pub const ORDERED_COLLECTION_STANDARD: &str =
    "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-orderedcollection";

/// The standard of the base kind `List` (no AS2 word: the plain ordered collection of any items; the nearest is
/// `OrderedCollection`).
pub const LIST_STANDARD: &str =
    "https://www.w3.org/TR/activitystreams-vocabulary/#dfn-orderedcollection";

/// The OWN fields of `Collection` (the fields of `Object` come first when it is resolved). Not a storage group, so
/// not in `kit::ALL`. Only ever appended.
///
/// - `item_kind`: optional; the NAME of the one kind all items share (a table displays such a collection with that
///   kind's fields as columns). Empty = items of any kind. Read as a `KindName` at the edge of the module.
pub const COLLECTION: Kit = Kit::new(
    "collection",
    COLLECTION_STANDARD,
    "application/activity+json",
    &[KitField::new(
        "item_kind",
        B::Text,
        "CUT-object-layer D2: a collection may declare the kind of its items (a table shows it)",
    )
    .label("collection.item-kind")],
);
