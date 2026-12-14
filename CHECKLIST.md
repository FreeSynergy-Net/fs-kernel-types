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
- [ ] Trait review C-PT1: AS2 `Profile` means "describes another object"; a permit or settings profile exported as AS2 must not claim `as:Profile` (wire type per sort).
- [ ] Trait review C-PT2: fs-person `Profile.describes` is a pub `String` holding the anchor link; PT-3 makes it private store data and a `Reference`.
- [ ] Trait review C-PT3: migration of stored records of kind `Profile` (person and settings) to the sort kinds, one step per module when touched.
- [ ] Trait review C-PT4: the shared field-state object (PT-2b) is also the basis of product members (VG-3); `GroupMember` disappears into a `TemplateRule`.
