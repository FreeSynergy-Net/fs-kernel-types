//! The macro `floor_facts!`: each floor fact is written once.
//!
//! Pattern: Builder (declarative) - one written line gives the const and its row in the list.

/// Writes each floor fact ONCE and emits both its `const` and its row in the list. Form:
///
/// ```
/// fs_kernel_types::floor_facts! {
///     pub const FLOOR_FACTS;
///     pub const ROOTS = ("kernel.roots", "1.0.0", b"\x01\x02");
///     pub const GUARD = ("kernel.guard", "1.0.0", b"\x03");
/// }
/// let list = fs_kernel_types::kernel_object::FloorList::new(FLOOR_FACTS).unwrap();
/// assert_eq!(list.facts().len(), 2);
/// assert_eq!(ROOTS.name, "kernel.roots");
/// ```
///
/// It emits one `const` per fact (a `FloorFact`) and `FLOOR_FACTS`, a `&[FloorFact]` of the same facts in written order.
/// No build script: a build script cannot read compiled constants, so the list and the facts share one source line.
#[macro_export]
macro_rules! floor_facts {
    (
        $list_vis:vis const $list:ident;
        $( $vis:vis const $fact:ident = ($name:expr, $version:expr, $digest:expr); )+
    ) => {
        $(
            $vis const $fact: $crate::kernel_object::FloorFact =
                $crate::kernel_object::FloorFact::new($name, $version, $digest);
        )+
        $list_vis const $list: &[$crate::kernel_object::FloorFact] = &[ $( $fact ),+ ];
    };
}
