# Checklist of fs-kernel-types

What is left to complete this repo. One open line per item; a done item is ticked in the same commit that does the work.

- [ ] `crates/fs-types/tests/inherit.rs:41` the batch-order test compares only the length of the catalog file, not its bytes; compare the bytes, and add a reversed batch to the conformance row K1 (`crates/fs-types/src/kit/inheritance.rs:71`).
- [ ] `crates/fs-types/src/describe/narrows.rs:56` narrowing a reference target to a kind that extends it is refused (only equal targets pass); allow it once kinds of kinds are referenced.
- [ ] `crates/fs-types/src/kit/inheritance.rs:223` the doc says rows K1 to K7 but the check also runs K8; fix the doc and split the file (241 lines) into one file per row.
- [ ] `crates/fs-types/src/describe/resolve.rs:73` `UnknownParent` could carry a hint when only the case differs from a known kind name (`object` against `Object`).
- [ ] Trait review C1: record the pinned version of a parent in the catalog file (`extends` carries names only today); this is MS-3.
- [ ] Trait review C2: an explicit `self` marker for command references instead of rebinding by name (needs a new schema field).
- [ ] Trait review C3: `TypeDescription.name`, `program` and `standard` stay `String` until the checked-name change CV-2b; `KindSheet::kind()` already returns `KindName`.
- [ ] MS-3: parent pinned versions in the catalog file (see C1), emitter side and reader side.
- [ ] `crates/fs-types/src/describe/resolve.rs` document that a child cannot extend a parent with parts this version does not know (the emitter must be at least as new as the catalogs it extends).
- [ ] UN-1b: the `UnitTable` adapter over `octofhir-ucum` (pin exactly, feature `ucum`; build it on MSRV 1.89 in CI first; card: UCUM table terms of use in the licence list).
- [ ] UN-1: `Dimension::moved_by` takes the step in the SAME dimension; a step in a separate difference dimension (`thermal-difference`) needs a data link between the two entries (decide with UN-2).
- [ ] UN-1: the generic data-entry registry base (cross-check D1) is not built: `Dimensions` is the plain `BTreeMap` registry of the review; extract the base when the second kind of it (task outcomes, deal kinds) needs it.
- [ ] UN-1: `Scale::check_unit` and `Dimension::from_table` are not in the review signatures; confirm them in the bundle review.

