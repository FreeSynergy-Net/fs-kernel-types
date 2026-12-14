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
- [ ] PT-2b follow-up: each sort brings its `TemplateRule` as data in its own module (person: direct parent kind and the list of sensitive fields; permit: only narrow, over `ProfileSubject::check`; settings: layer below; product member: its group); none exists yet, only the test doubles in `crates/fs-types/tests/field_states_support/mod.rs`.
- [ ] PT-2b follow-up: callers adapt `Result<_, FieldStateProblem>` to `Ruling` (fs-kernel-decision) in the sort's door; one adapter, written with PT-3.
- [ ] PT-2b follow-up: `FieldStates::adopting` takes `&[PartName]`; add a helper that takes the `FieldDescription`s of a template kind once PT-3 shows the call site (a field name is a `String` there, CV-2b).
- [ ] PT-2b follow-up: the stored form of `FieldStates` (own values and inherited names) is the owner module's table; no capnp type here by design. If two modules want one wire form, add it in an appended schema struct.
- [x] Trait review C-LC2 (2026-12-14): `Source` is provenance; the shared value object `Provenance` (where a fact came from) lives in fs-types, additive (`crates/fs-types/src/provenance.rs`). Next: the profile filter (PT-10) and imports use it instead of a new `Source`.
- [ ] Trait review C-VG1: the cut `CUT-variants-and-galleries.md` still shows a VG-2b row and D4b; replace with "see PT-2b" (PT-2b moved to the profile-tree cut).
- [ ] Trait review C-VG2: `Medium` (the form: `picture-2d`, `model-3d`) is not `MediaType` (the IANA type of the bytes): one doc line each in both places; and `fs_types::MediaType` against `MediaType(String)` in fs-kernel-formats is an existing double definition (card at fs-kernel-formats).
- [ ] Trait review C-VG3: icons and sounds (fs-icons-base, fs-sounds-base) move onto `Variants` with the `Medium` axis (VG-0 stock section 8, cards 1 to 4); stays a card until the gallery module (VG-3) needs it.
- [ ] VG-2 follow-up: the entries of `Medium` (`picture-2d`, `model-3d`, `sound`) are data of the generic data-entry registry (cut cross-check D1); no entry list exists in code, the registry base does not exist yet.
